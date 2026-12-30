package top.fpsmaster.music

import top.fpsmaster.music.http.MusicHttp
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertTrue

class UnavailableApiTest {
    private class FakeHttp(private val body: String) : MusicHttp() {
        private fun response() = Response(200, body, body.toByteArray(), emptyMap())
        override fun get(url: String, query: Map<String, String>, headers: Map<String, String>, cookies: Map<String, String>) = response()
        override fun postForm(url: String, form: Map<String, String>, headers: Map<String, String>, cookies: Map<String, String>) = response()
        override fun postJson(url: String, json: String, query: Map<String, String>, headers: Map<String, String>, cookies: Map<String, String>) = response()
    }

    @Test
    fun `both platforms reject changed search schemas instead of reporting zero results`() {
        val netease = NeteaseMusicApi(FakeHttp("""{"code":200}"""))
        val qq = QQMusicApi(FakeHttp("""{"music.search.SearchCgiService.DoSearchForQQMusicDesktop":{"code":0,"data":{}}}"""))
        for (search in listOf<() -> Any>({ netease.search("test") }, { qq.search("test") })) {
            val error = assertFailsWith<MusicApiException> { search() }
            assertEquals(MusicErrorKind.BAD_RESPONSE, error.kind)
            assertTrue(error.userMessage.contains("可能已变更或失效"))
        }
    }

    @Test
    fun `valid empty searches remain empty`() {
        assertTrue(NeteaseMusicApi(FakeHttp("""{"code":200,"result":{"songCount":0}}""")).search("test").isEmpty())
        assertTrue(QQMusicApi(FakeHttp("""{"music.search.SearchCgiService.DoSearchForQQMusicDesktop":{"code":0,"data":{"body":{"song":{"list":[]}}}}}""")).search("test").isEmpty())
    }

    @Test
    fun `broken lyric and qr responses use the public exception without logging`() {
        val error = assertFailsWith<MusicApiException> {
            QQMusicApi(FakeHttp("<html>Unavailable</html>")).getLyric(
                Track(MusicSource.QQ, "1", mid = "mid", name = "Test", artists = "")
            )
        }
        assertEquals(MusicErrorKind.BAD_RESPONSE, error.kind)
        assertEquals(MusicErrorKind.BAD_RESPONSE, assertFailsWith<MusicApiException> {
            NeteaseMusicApi(FakeHttp("<html>Unavailable</html>")).checkQrCode(QrCode("test", "test"))
        }.kind)
    }
}
