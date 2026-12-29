//! Job system: typed long-running operations with real progress,
//! cancellation, retry and persistent metadata.
//!
//! Progress is only ever what the worker reports (bytes, chunks, cues);
//! indeterminate stages report `progress: None` instead of a fake number.
//! Metadata is persisted to `jobs.json` in the data directory so a
//! restarted process (or a reconnected MCP client) sees accepted jobs;
//! jobs that were running when the process died are marked
//! `interrupted` and can be retried — they are never silently lost or
//! reported as succeeded.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::{MediaError, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobKind {
    Inspect,
    Extract,
    ModelInstall,
    Transcribe,
    Segment,
    Translate,
    Export,
    Mux,
    Pipeline,
}

impl JobKind {
    pub fn name(&self) -> &'static str {
        match self {
            JobKind::Inspect => "inspect",
            JobKind::Extract => "extract",
            JobKind::ModelInstall => "model_install",
            JobKind::Transcribe => "transcribe",
            JobKind::Segment => "segment",
            JobKind::Translate => "translate",
            JobKind::Export => "export",
            JobKind::Mux => "mux",
            JobKind::Pipeline => "pipeline",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Queued,
    Running,
    Succeeded,
    Failed,
    Cancelled,
    Interrupted,
}

impl JobStatus {
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            JobStatus::Succeeded
                | JobStatus::Failed
                | JobStatus::Cancelled
                | JobStatus::Interrupted
        )
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Job {
    pub id: String,
    pub kind: JobKind,
    pub status: JobStatus,
    pub stage: String,
    /// 0.0..=1.0 when the worker can measure it; None = indeterminate.
    pub progress: Option<f64>,
    pub created_at_ms: u64,
    pub updated_at_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Original request payload, kept so retry can re-dispatch the job.
    pub request: serde_json::Value,
    /// Result payload (ids/paths/summaries) on success.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(default)]
    pub attempts: u32,
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Opaque job id: time + pid + counter, no user data embedded.
pub fn new_job_id() -> String {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("job-{:x}-{:x}-{:x}", now_ms(), std::process::id(), n)
}

struct Inner {
    jobs: HashMap<String, Job>,
    cancels: HashMap<String, Arc<AtomicBool>>,
}

/// Persistent job registry + thread runner. One instance per process;
/// the desktop app, CLI and MCP server each own theirs over the same
/// on-disk metadata format.
pub struct JobManager {
    path: PathBuf,
    inner: Mutex<Inner>,
    /// Serializes mutation+persist and reads that must observe the
    /// persisted state. Without it, concurrent progress/terminal
    /// updates could rename an older snapshot over a newer one, and a
    /// reader could observe `Succeeded` in memory before `jobs.json`
    /// contained it (a reopened manager then marked it interrupted).
    persist_lock: Mutex<()>,
}

pub struct JobContext {
    manager: Arc<JobManager>,
    pub id: String,
    cancel: Arc<AtomicBool>,
}

impl JobContext {
    pub fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
    pub fn cancel_flag(&self) -> Arc<AtomicBool> {
        self.cancel.clone()
    }
    pub fn check_cancelled(&self) -> Result<()> {
        if self.cancelled() {
            Err(MediaError::Cancelled)
        } else {
            Ok(())
        }
    }
    /// Report a real stage transition and measured progress.
    pub fn report(&self, stage: &str, progress: Option<f64>) {
        self.manager.update(&self.id, |job| {
            job.stage = stage.to_string();
            job.progress = progress.map(|p| p.clamp(0.0, 1.0));
        });
    }
}

impl JobManager {
    /// Open (or create) the registry at `dir/jobs.json`. Jobs left in
    /// queued/running by a previous process become `interrupted`.
    pub fn open(dir: PathBuf) -> Result<Arc<Self>> {
        std::fs::create_dir_all(&dir)?;
        let path = dir.join("jobs.json");
        let mut jobs: HashMap<String, Job> = HashMap::new();
        if let Ok(raw) = std::fs::read_to_string(&path) {
            if let Ok(list) = serde_json::from_str::<Vec<Job>>(&raw) {
                for mut job in list {
                    if matches!(job.status, JobStatus::Queued | JobStatus::Running) {
                        job.status = JobStatus::Interrupted;
                        job.error =
                            Some("process restarted while job was running; retry to resume".into());
                        job.updated_at_ms = now_ms();
                    }
                    jobs.insert(job.id.clone(), job);
                }
            }
        }
        let manager = Arc::new(Self {
            path,
            inner: Mutex::new(Inner {
                jobs,
                cancels: HashMap::new(),
            }),
            persist_lock: Mutex::new(()),
        });
        manager.persist();
        Ok(manager)
    }

    fn persist(&self) {
        let _guard = self.persist_lock.lock().unwrap_or_else(|e| e.into_inner());
        self.persist_locked();
    }

    /// Caller must hold `persist_lock`.
    fn persist_locked(&self) {
        let list: Vec<Job> = {
            let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            let mut v: Vec<Job> = inner.jobs.values().cloned().collect();
            v.sort_by_key(|j| j.created_at_ms);
            v
        };
        if let Ok(raw) = serde_json::to_string_pretty(&list) {
            // Unique temp name: two managers/processes over the same
            // directory must not write through one shared temp file.
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let tmp = PathBuf::from(format!(
                "{}.tmp-{}-{n}",
                self.path.display(),
                std::process::id()
            ));
            if std::fs::write(&tmp, raw).is_ok() && std::fs::rename(&tmp, &self.path).is_err() {
                let _ = std::fs::remove_file(&tmp);
            }
        }
    }

    fn update(&self, id: &str, f: impl FnOnce(&mut Job)) {
        let _guard = self.persist_lock.lock().unwrap_or_else(|e| e.into_inner());
        {
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(job) = inner.jobs.get_mut(id) {
                f(job);
                job.updated_at_ms = now_ms();
            }
        }
        self.persist_locked();
    }

    pub fn get(&self, id: &str) -> Result<Job> {
        // Wait out any in-flight update so an observed terminal state
        // is already the persisted state.
        let _guard = self.persist_lock.lock().unwrap_or_else(|e| e.into_inner());
        self.inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .jobs
            .get(id)
            .cloned()
            .ok_or_else(|| MediaError::NotFound(format!("unknown job id {id}")))
    }

    pub fn list(&self) -> Vec<Job> {
        let _guard = self.persist_lock.lock().unwrap_or_else(|e| e.into_inner());
        let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let mut v: Vec<Job> = inner.jobs.values().cloned().collect();
        v.sort_by_key(|j| std::cmp::Reverse(j.created_at_ms));
        v
    }

    /// Create a job record without running it (the caller runs it via
    /// `spawn` or synchronously through `run_blocking`).
    pub fn create(&self, kind: JobKind, request: serde_json::Value) -> Job {
        let job = Job {
            id: new_job_id(),
            kind,
            status: JobStatus::Queued,
            stage: "queued".into(),
            progress: None,
            created_at_ms: now_ms(),
            updated_at_ms: now_ms(),
            error: None,
            request,
            result: None,
            attempts: 0,
        };
        let _guard = self.persist_lock.lock().unwrap_or_else(|e| e.into_inner());
        {
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            inner
                .cancels
                .insert(job.id.clone(), Arc::new(AtomicBool::new(false)));
            inner.jobs.insert(job.id.clone(), job.clone());
        }
        self.persist_locked();
        job
    }

    /// Run `work` on a background thread; returns immediately with the
    /// job id. The work receives a context for progress + cancellation.
    pub fn spawn<F>(self: &Arc<Self>, job_id: String, work: F) -> Result<String>
    where
        F: FnOnce(&JobContext) -> Result<serde_json::Value> + Send + 'static,
    {
        let cancel = {
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            if !inner.jobs.contains_key(&job_id) {
                return Err(MediaError::NotFound(format!("unknown job id {job_id}")));
            }
            let flag = Arc::new(AtomicBool::new(false));
            inner.cancels.insert(job_id.clone(), flag.clone());
            flag
        };
        let manager = self.clone();
        let id = job_id.clone();
        std::thread::spawn(move || {
            manager.update(&id, |job| {
                job.status = JobStatus::Running;
                job.stage = "starting".into();
                job.error = None;
                job.attempts += 1;
            });
            let ctx = JobContext {
                manager: manager.clone(),
                id: id.clone(),
                cancel: cancel.clone(),
            };
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(&ctx)));
            match outcome {
                Ok(Ok(result)) => manager.update(&id, |job| {
                    job.status = JobStatus::Succeeded;
                    job.stage = "done".into();
                    job.progress = Some(1.0);
                    job.result = Some(result);
                    job.error = None;
                }),
                Ok(Err(MediaError::Cancelled)) => manager.update(&id, |job| {
                    job.status = JobStatus::Cancelled;
                    job.stage = "cancelled".into();
                    job.error = Some("cancelled by user".into());
                }),
                Ok(Err(e)) => manager.update(&id, |job| {
                    job.status = JobStatus::Failed;
                    job.error = Some(e.to_string());
                }),
                Err(_) => manager.update(&id, |job| {
                    job.status = JobStatus::Failed;
                    job.error = Some("internal panic in job worker".into());
                }),
            }
        });
        Ok(job_id)
    }

    /// Convenience: create + spawn in one call.
    pub fn submit<F>(
        self: &Arc<Self>,
        kind: JobKind,
        request: serde_json::Value,
        work: F,
    ) -> Result<Job>
    where
        F: FnOnce(&JobContext) -> Result<serde_json::Value> + Send + 'static,
    {
        let job = self.create(kind, request);
        self.spawn(job.id.clone(), work)?;
        Ok(job)
    }

    /// Request cancellation. Running workers observe the flag at stage
    /// boundaries / chunk loops / subprocess polls; queued jobs that
    /// never started are marked cancelled immediately.
    pub fn cancel(&self, id: &str) -> Result<Job> {
        let flag = {
            let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            inner.cancels.get(id).cloned()
        };
        let job = self.get(id)?;
        if job.status.is_terminal() {
            return Ok(job);
        }
        if let Some(flag) = flag {
            flag.store(true, Ordering::Relaxed);
        }
        if job.status == JobStatus::Queued {
            self.update(id, |j| {
                j.status = JobStatus::Cancelled;
                j.stage = "cancelled".into();
            });
        }
        self.get(id)
    }

    /// Prepare a failed/cancelled/interrupted job for retry: resets it to
    /// queued with a fresh cancel flag. The caller re-dispatches work
    /// from `job.request` (service layer) and calls `spawn`.
    pub fn prepare_retry(&self, id: &str) -> Result<Job> {
        let job = self.get(id)?;
        match job.status {
            JobStatus::Failed | JobStatus::Cancelled | JobStatus::Interrupted => {}
            other => {
                return Err(MediaError::InvalidArgument(format!(
                    "job {id} is {other:?}; only failed/cancelled/interrupted jobs can retry"
                )))
            }
        }
        {
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            inner
                .cancels
                .insert(id.to_string(), Arc::new(AtomicBool::new(false)));
        }
        self.update(id, |j| {
            j.status = JobStatus::Queued;
            j.stage = "queued".into();
            j.progress = None;
            j.error = None;
            j.result = None;
        });
        self.get(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn tmpdir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "avatype-jobs-{name}-{}-{}",
            std::process::id(),
            now_ms()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn wait_terminal(m: &JobManager, id: &str) -> Job {
        for _ in 0..200 {
            let job = m.get(id).unwrap();
            if job.status.is_terminal() {
                return job;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("job did not finish");
    }

    #[test]
    fn job_lifecycle_progress_and_persistence() {
        let dir = tmpdir("lifecycle");
        let m = JobManager::open(dir.clone()).unwrap();
        let job = m
            .submit(
                JobKind::Transcribe,
                serde_json::json!({"path": "x.wav"}),
                |ctx| {
                    ctx.report("transcribing", Some(0.5));
                    Ok(serde_json::json!({"transcript_id": "t1"}))
                },
            )
            .unwrap();
        let done = wait_terminal(&m, &job.id);
        assert_eq!(done.status, JobStatus::Succeeded);
        assert_eq!(done.progress, Some(1.0));
        // Restart: succeeded job survives, not marked interrupted.
        let m2 = JobManager::open(dir.clone()).unwrap();
        assert_eq!(m2.get(&job.id).unwrap().status, JobStatus::Succeeded);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancellation_and_retry() {
        let dir = tmpdir("cancel");
        let m = JobManager::open(dir.clone()).unwrap();
        let job = m
            .submit(JobKind::Extract, serde_json::json!({}), |ctx| {
                for _ in 0..500 {
                    ctx.check_cancelled()?;
                    std::thread::sleep(Duration::from_millis(5));
                }
                Ok(serde_json::json!({}))
            })
            .unwrap();
        std::thread::sleep(Duration::from_millis(50));
        m.cancel(&job.id).unwrap();
        let done = wait_terminal(&m, &job.id);
        assert_eq!(done.status, JobStatus::Cancelled);
        let retried = m.prepare_retry(&job.id).unwrap();
        assert_eq!(retried.status, JobStatus::Queued);
        m.spawn(job.id.clone(), |_ctx| Ok(serde_json::json!({"ok": true})))
            .unwrap();
        assert_eq!(wait_terminal(&m, &job.id).status, JobStatus::Succeeded);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn running_job_becomes_interrupted_on_restart() {
        let dir = tmpdir("restart");
        std::fs::create_dir_all(&dir).unwrap();
        let job = Job {
            id: "job-test".into(),
            kind: JobKind::Mux,
            status: JobStatus::Running,
            stage: "muxing".into(),
            progress: Some(0.3),
            created_at_ms: 1,
            updated_at_ms: 1,
            error: None,
            request: serde_json::json!({}),
            result: None,
            attempts: 1,
        };
        std::fs::write(
            dir.join("jobs.json"),
            serde_json::to_string(&vec![job]).unwrap(),
        )
        .unwrap();
        let m = JobManager::open(dir.clone()).unwrap();
        assert_eq!(m.get("job-test").unwrap().status, JobStatus::Interrupted);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
