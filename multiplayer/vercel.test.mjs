import assert from "node:assert/strict";
import test from "node:test";
import endpoint from "../Kairox-Mania-Vercel/api/multiplayer.mjs";
import rootEndpoint from "../api/multiplayer.mjs";

const address = "https://kairox.example/api/multiplayer";

test("Vercel serves one canonical handler from either project layout", async (t) => {
    assert.strictEqual(endpoint, rootEndpoint);
    const previous = process.env.KAIROX_MULTIPLAYER_ORIGIN;
    t.after(() => {
        if (previous === undefined) delete process.env.KAIROX_MULTIPLAYER_ORIGIN;
        else process.env.KAIROX_MULTIPLAYER_ORIGIN = previous;
    });
    delete process.env.KAIROX_MULTIPLAYER_ORIGIN;
    assert.equal((await endpoint.fetch(new Request(address))).status, 503);
    assert.equal((await endpoint.fetch(new Request(address, { method: "POST" }))).status, 405);
    process.env.KAIROX_MULTIPLAYER_ORIGIN = "https://game.example";
    const config = await endpoint.fetch(new Request(address + "?config=1"));
    const body = await config.text();
    assert.equal(Number(config.headers.get("content-length")), Buffer.byteLength(body));
    assert.deepEqual(JSON.parse(body), { websocket: "wss://game.example/play", protocol: 3 });
    const live = { online: true, active: 1, rooms: [], leaders: [] };
    t.mock.method(globalThis, "fetch", async (url) => {
        assert.equal(url.href, "https://game.example/status");
        return Response.json(live);
    });
    assert.deepEqual(await (await endpoint.fetch(new Request(address))).json(),
        { ...live, websocket: "wss://game.example/play" });
});
