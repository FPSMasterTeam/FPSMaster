package top.fpsmaster.modules.music;

import top.fpsmaster.modules.i18n.Language;
import top.fpsmaster.music.MusicApiException;

public final class MusicErrors {
    private MusicErrors() {
    }

    /** User-facing reason for a failed request, by Cadence's error kind rather than its English message. */
    public static String describe(Throwable error, Language language) {
        if (!(error instanceof MusicApiException)) {
            return String.format(language.get("music.error.unknown"), error.getClass().getSimpleName());
        }
        MusicApiException api = (MusicApiException) error;
        switch (api.getKind()) {
            case NETWORK:
                return language.get("music.error.network");
            case TIMEOUT:
                return language.get("music.error.timeout");
            case NOT_LOGGED_IN:
                return language.get("music.error.notloggedin");
            case RISK_CONTROL:
                return language.get("music.error.risk");
            case SERVICE_UNAVAILABLE:
                return language.get("music.error.service_unavailable");
            case BAD_RESPONSE:
                return language.get("music.error.badresponse");
            default:
                Integer code = api.getPlatformCode();
                return String.format(language.get("music.error.api"), code == null ? "?" : String.valueOf(code));
        }
    }
}
