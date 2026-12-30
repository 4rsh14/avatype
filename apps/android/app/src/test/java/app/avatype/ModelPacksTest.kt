package app.avatype

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * JVM unit tests for the generic multi-pack rules: every one of
 * the 20 multi-language packs behaves the same way, a language
 * is available when ANY covering pack is installed, and
 * selection resolves to an installed covering pack instead of
 * downloading the smallest one again.
 */
class ModelPacksTest {

    @Test
    fun manifestParityCounts() {
        assertEquals(38, ModelPacks.packBytes.size)
        assertEquals(38, ModelPacks.allPackIds.size)
        assertEquals(38, ModelPacks.PACK_LANGUAGES.size)
        assertEquals(73, Languages.all.size)
        assertEquals(73, Languages.all.map { it.code }.distinct().size)
        // 20 multi-language packs, 18 single-language packs.
        assertEquals(
            20,
            ModelPacks.PACK_LANGUAGES.values.count { it.size > 1 },
        )
        assertEquals(
            18,
            ModelPacks.PACK_LANGUAGES.values.count { it.size == 1 },
        )
        // 73 languages + 5 extra memberships from the overlaps
        // (en in 4 packs, fa in 2, bn in 2).
        assertEquals(78, ModelPacks.PACK_LANGUAGES.values.sumOf { it.size })
        assertEquals(
            78,
            Languages.all.sumOf { it.packs.size },
        )
        // No pack is empty, no language is packless, and every
        // covering pack is a real manifest pack with a size.
        for ((pack, codes) in ModelPacks.PACK_LANGUAGES) {
            assertTrue(pack, codes.isNotEmpty())
            assertTrue(pack, ModelPacks.packBytes.containsKey(pack))
        }
        for (language in Languages.all) {
            assertTrue(language.code, language.packs.isNotEmpty())
            for (pack in language.packs) {
                assertTrue(pack, pack in ModelPacks.allPackIds)
                assertTrue(
                    "${language.code} in $pack",
                    language.code in ModelPacks.PACK_LANGUAGES.getValue(pack),
                )
            }
        }
    }

    @Test
    fun coveringPacksAreSmallestFirst() {
        assertEquals(
            listOf("en-fa", "en-km", "en-es-it-pt", "en-ru-uk"),
            ModelPacks.coveringPacks("en"),
        )
        assertEquals(listOf("en-fa", "fa"), ModelPacks.coveringPacks("fa"))
        assertEquals(
            listOf("bn", "gu-bn-pa-si-or-as"),
            ModelPacks.coveringPacks("bn"),
        )
        // Generic invariant for all 73: packs sorted by manifest bytes.
        for (language in Languages.all) {
            val sizes = language.packs.map {
                ModelPacks.packBytes.getValue(it)
            }
            assertEquals(language.code, sizes.sorted(), sizes)
            assertEquals(language.code, language.packs.first(), language.pack)
        }
    }

    @Test
    fun packLanguagesIncludesOverlapLanguages() {
        // The old pinned mapping dropped "en" from these packs.
        assertEquals(
            listOf("en", "es", "it", "pt"),
            ModelPacks.PACK_LANGUAGES.getValue("en-es-it-pt"),
        )
        assertEquals(
            listOf("en", "km"),
            ModelPacks.PACK_LANGUAGES.getValue("en-km"),
        )
        assertEquals(
            listOf("en", "ru", "uk"),
            ModelPacks.PACK_LANGUAGES.getValue("en-ru-uk"),
        )
        assertEquals(
            listOf("en", "fa"),
            ModelPacks.PACK_LANGUAGES.getValue("en-fa"),
        )
        assertEquals(listOf("fa"), ModelPacks.PACK_LANGUAGES.getValue("fa"))
        assertEquals(
            listOf("as", "bn", "gu", "or", "pa", "si"),
            ModelPacks.PACK_LANGUAGES.getValue("gu-bn-pa-si-or-as"),
        )
        assertEquals(
            ModelPacks.PACK_LANGUAGES.getValue("en-es-it-pt"),
            ModelPacks.packLanguages("en-es-it-pt").map { it.code },
        )
        assertTrue(ModelPacks.packLanguages("no-such-pack").isEmpty())
    }

    @Test
    fun englishReusesInstalledEnEsItPtWithNoDownload() {
        val installed = setOf("en-es-it-pt")
        for (code in listOf("en", "es", "it", "pt")) {
            assertTrue(code, ModelPacks.isLanguageAvailable(code, installed))
            assertEquals(
                code,
                "en-es-it-pt",
                ModelPacks.resolvePack(code, installed),
            )
        }
        // Persian is not in that pack and must not claim to be.
        assertFalse(ModelPacks.isLanguageAvailable("fa", installed))
        assertEquals("en-fa", ModelPacks.resolvePack("fa", installed))
    }

    @Test
    fun sixLanguagePacksCoverEveryMember() {
        val balkan = setOf("bg-sr-hr-bs-sl-mk")
        assertEquals(
            listOf("bg", "bs", "hr", "mk", "sl", "sr"),
            ModelPacks.PACK_LANGUAGES.getValue("bg-sr-hr-bs-sl-mk"),
        )
        for (code in listOf("bg", "sr", "hr", "bs", "sl", "mk")) {
            assertTrue(code, ModelPacks.isLanguageAvailable(code, balkan))
            assertEquals(
                code,
                "bg-sr-hr-bs-sl-mk",
                ModelPacks.resolvePack(code, balkan),
            )
        }
        assertFalse(ModelPacks.isLanguageAvailable("en", balkan))

        val germanic = setOf("nl-sv-no-da-is-af")
        for (code in listOf("nl", "sv", "no", "da", "is", "af")) {
            assertTrue(code, ModelPacks.isLanguageAvailable(code, germanic))
            assertEquals(
                code,
                "nl-sv-no-da-is-af",
                ModelPacks.resolvePack(code, germanic),
            )
        }

        val indic = setOf("gu-bn-pa-si-or-as")
        for (code in listOf("gu", "bn", "pa", "si", "or", "as")) {
            assertTrue(code, ModelPacks.isLanguageAvailable(code, indic))
            assertEquals(
                code,
                "gu-bn-pa-si-or-as",
                ModelPacks.resolvePack(code, indic),
            )
        }
    }

    @Test
    fun frDeCoversBothDirections() {
        val installed = setOf("fr-de")
        assertTrue(ModelPacks.isLanguageAvailable("fr", installed))
        assertTrue(ModelPacks.isLanguageAvailable("de", installed))
        assertEquals("fr-de", ModelPacks.resolvePack("fr", installed))
        assertEquals("fr-de", ModelPacks.resolvePack("de", installed))
        assertFalse(ModelPacks.isLanguageAvailable("en", installed))
    }

    @Test
    fun englishAvailableFromAnyOfItsFourPacks() {
        for (pack in listOf("en-fa", "en-km", "en-es-it-pt", "en-ru-uk")) {
            assertTrue(pack, ModelPacks.isLanguageAvailable("en", setOf(pack)))
            assertEquals(pack, pack, ModelPacks.resolvePack("en", setOf(pack)))
        }
        // Nothing installed: offer the smallest download.
        assertFalse(ModelPacks.isLanguageAvailable("en", emptySet()))
        assertEquals("en-fa", ModelPacks.resolvePack("en", emptySet()))
        // Several installed: smallest installed wins by default…
        assertEquals(
            "en-km",
            ModelPacks.resolvePack("en", setOf("en-ru-uk", "en-km")),
        )
        // …but the current pack is kept when installed+covering,
        // so cycling/selecting never switches packs needlessly.
        assertEquals(
            "en-es-it-pt",
            ModelPacks.resolvePack(
                "en",
                setOf("en-fa", "en-es-it-pt"),
                currentPack = "en-es-it-pt",
            ),
        )
        // Current pack covering but not installed loses to an
        // installed covering pack (zero download beats loyalty).
        assertEquals(
            "en-km",
            ModelPacks.resolvePack(
                "en",
                setOf("en-km"),
                currentPack = "en-fa",
            ),
        )
        // A current pack that does not cover the language is ignored.
        assertEquals(
            "en-fa",
            ModelPacks.resolvePack(
                "en",
                setOf("fr-de"),
                currentPack = "fr-de",
            ),
        )
    }

    @Test
    fun deletionSyncsAvailability() {
        val before = setOf("en-fa", "en-km")
        assertTrue(ModelPacks.isLanguageAvailable("en", before))
        assertTrue(ModelPacks.isLanguageAvailable("fa", before))

        // Delete en-fa, en-km remains: English stays, Persian goes.
        val after = setOf("en-km")
        assertTrue(ModelPacks.isLanguageAvailable("en", after))
        assertEquals("en-km", ModelPacks.resolvePack("en", after))
        assertFalse(ModelPacks.isLanguageAvailable("fa", after))
        assertEquals("en-fa", ModelPacks.resolvePack("fa", after))

        // With the standalone fa pack installed, Persian survives
        // the en-fa deletion and resolves onto fa.
        val withFa = setOf("en-km", "fa")
        assertTrue(ModelPacks.isLanguageAvailable("fa", withFa))
        assertEquals("fa", ModelPacks.resolvePack("fa", withFa))
    }

    @Test
    fun persianAndBengaliOverlaps() {
        assertTrue(ModelPacks.isLanguageAvailable("fa", setOf("fa")))
        assertEquals("fa", ModelPacks.resolvePack("fa", setOf("fa")))
        assertFalse(ModelPacks.isLanguageAvailable("en", setOf("fa")))

        assertTrue(
            ModelPacks.isLanguageAvailable("bn", setOf("gu-bn-pa-si-or-as")),
        )
        assertEquals(
            "gu-bn-pa-si-or-as",
            ModelPacks.resolvePack("bn", setOf("gu-bn-pa-si-or-as")),
        )
        assertTrue(ModelPacks.isLanguageAvailable("bn", setOf("bn")))
        assertFalse(ModelPacks.isLanguageAvailable("gu", setOf("bn")))
        assertEquals("bn", ModelPacks.resolvePack("bn", emptySet()))
    }

    @Test
    fun everyLanguageAndPackBehavesGenerically() {
        for (language in Languages.all) {
            // Nothing installed: smallest covering download.
            assertFalse(
                language.code,
                ModelPacks.isLanguageAvailable(language, emptySet()),
            )
            assertEquals(
                language.code,
                language.packs.first(),
                ModelPacks.resolvePack(language, emptySet()),
            )
            // Each covering pack alone makes it available and is
            // the pack that gets resolved (zero download).
            for (pack in language.packs) {
                assertTrue(
                    "${language.code} via $pack",
                    ModelPacks.isLanguageAvailable(language, setOf(pack)),
                )
                assertEquals(
                    "${language.code} via $pack",
                    pack,
                    ModelPacks.resolvePack(language, setOf(pack)),
                )
            }
            // Everything installed: smallest, unless current.
            assertEquals(
                language.code,
                language.packs.first(),
                ModelPacks.resolvePack(language, ModelPacks.allPackIds),
            )
            assertEquals(
                language.code,
                language.packs.last(),
                ModelPacks.resolvePack(
                    language,
                    ModelPacks.allPackIds,
                    currentPack = language.packs.last(),
                ),
            )
        }
        for ((pack, codes) in ModelPacks.PACK_LANGUAGES) {
            for (code in codes) {
                assertTrue(
                    "$code via $pack",
                    ModelPacks.isLanguageAvailable(code, setOf(pack)),
                )
                assertEquals(
                    "$code via $pack",
                    pack,
                    ModelPacks.resolvePack(
                        code, setOf(pack), currentPack = pack,
                    ),
                )
            }
        }
    }

    @Test
    fun unknownLanguageIsUnavailable() {
        assertTrue(ModelPacks.coveringPacks("xx").isEmpty())
        assertFalse(ModelPacks.isLanguageAvailable("xx", ModelPacks.allPackIds))
        assertNull(ModelPacks.resolvePack("xx", ModelPacks.allPackIds))
    }
}
