# AvaType — Ελληνικά

Το AvaType είναι δωρεάν, ανοιχτού κώδικα, **φωνητική πληκτρολόγηση χωρίς σύνδεση** για Linux, Windows, macOS, Android και iOS. Χρησιμοποιεί τα μοντέλα TinyASR INT4 του Telegram: μία λήψη περίπου 36 MB και στη συνέχεια όλα λειτουργούν χωρίς internet. Χωρίς λογαριασμό, χωρίς cloud, χωρίς παρακολούθηση — η φωνή σας δεν φεύγει ποτέ από τη συσκευή σας.

## Κατάσταση

Πρώιμη ανάπτυξη (0.1.0, δεν έχει κυκλοφορήσει ακόμη). Δείτε το αγγλικό README για την πλήρη κατάσταση.

## Δημιουργία από πηγαίο κώδικα

```sh
git clone https://github.com/4rsh14/avatype.git
cd avatype
cargo build --release -p avatype-cli
./target/release/avatype download-model
./target/release/avatype languages
```

## Άδεια

Το AvaType διανέμεται υπό την GNU General Public License v3.0 ή νεότερη (GPL-3.0-or-later), την ίδια άδεια με το TinyASR και τα μοντέλα του.

## Σύνδεσμοι

- [English README](README.md)
- [فارسی](README.fa.md)
- [Documentation](docs/)

_Αυτή η μετάφραση είναι μηχανική και προκαταρκτική· οι συνεισφορές για τη βελτίωσή της είναι ευπρόσδεκτες._
