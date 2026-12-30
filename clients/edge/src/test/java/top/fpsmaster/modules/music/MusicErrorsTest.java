package top.fpsmaster.modules.music;

import org.junit.jupiter.api.Test;
import top.fpsmaster.modules.i18n.Language;
import top.fpsmaster.music.MusicApiException;
import top.fpsmaster.music.MusicErrorKind;

import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.Properties;

import static org.junit.jupiter.api.Assertions.*;

class MusicErrorsTest {
    @Test
    void serviceFailureUsesTheBundledTranslationWithoutExposingTechnicalDetails() throws IOException {
        for (String locale : new String[]{"zh_cn", "en_us"}) {
            Language language = readLanguage(locale);
            MusicApiException error = new MusicApiException("raw response", null,
                    MusicErrorKind.SERVICE_UNAVAILABLE, 503);
            String text = MusicErrors.describe(error, language);
            assertEquals(language.get("music.error.service_unavailable"), text);
            assertFalse(text.startsWith("music."));
            assertFalse(text.contains("raw response"));
            assertFalse(text.contains("503"));
        }
    }

    @Test
    void businessErrorsKeepTheirPlatformCode() throws IOException {
        MusicApiException error = new MusicApiException("raw response", null, MusicErrorKind.API_ERROR, 400);
        assertTrue(MusicErrors.describe(error, readLanguage("en_us")).contains("400"));
    }

    private static Language readLanguage(String locale) throws IOException {
        String path = "/assets/minecraft/client/lang/" + locale + ".lang";
        Properties strings = new Properties();
        try (InputStream stream = MusicErrorsTest.class.getResourceAsStream(path)) {
            assertNotNull(stream);
            strings.load(new InputStreamReader(stream, StandardCharsets.UTF_8));
        }
        Language language = new Language();
        for (String key : strings.stringPropertyNames()) language.put(key, strings.getProperty(key));
        return language;
    }
}
