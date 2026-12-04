import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { Lobby } from "./lobby.mjs";

const native = process.env.KAIROX_TEST_SIM_LIBRARY;
let newSimulation;
if (native) {
    const { dlopen } = await import("node:ffi");
    const { functions } = dlopen(native, {
        start: { return: "i32", arguments: ["u32", "u32", "u32"] },
        tick: { return: "i32", arguments: ["u32", "u32", "u32"] },
        snapshot: { return: "i32", arguments: ["u32", "u32"] },
        stop: { return: "void", arguments: ["u32"] },
    });
    newSimulation = () => functions;
} else {
    const compiled = await WebAssembly.compile(await readFile(new URL("./simulation.wasm", import.meta.url)));
    newSimulation = () => new WebAssembly.Instance(compiled, {}).exports;
}

function fixture() {
    let now = 10_000;
    let serial = 0;
    const rooms = new Map();
    const scores = new Map();
    const records = new Set();
    const storage = {
        save: (room) => rooms.set(room.code, structuredClone(room)),
        remove: (code) => rooms.delete(code),
        record: (id, profile, name) => {
            if (records.has(id)) return;
            records.add(id);
            scores.set(profile, { name, wins: (scores.get(profile)?.wins ?? 0) + 1 });
        },
        leaders: () => [...scores.values()].sort((a, b) => b.wins - a.wins),
    };
    const sim = newSimulation();
    let server = new Lobby(sim, storage, [], () => now);
    const advance = (milliseconds) => { now += milliseconds; };
    const client = ({ id = String(++serial), profile = id.padStart(32, "0"), ip = "test" } = {}) => {
        const messages = [];
        const closed = [];
        const peer = server.attach(id, ip, (text) => messages.push(JSON.parse(text)),
            (code, reason) => closed.push({ code, reason }));
        assert.ok(peer);
        return {
            id, profile, ip, closed, messages,
            send(op, fields = {}) {
                server.handle(peer, JSON.stringify({ op, v: 3, course: 0, hero: 0, power: 0, profile, ...fields }));
            },
            raw(packet) { server.handle(peer, packet); },
            last(op) { return messages.findLast((message) => message.op === op); },
        };
    };
    return {
        client, advance,
        status: () => server.directory(),
        detach: (peer) => server.detach(peer.id),
        restart() {
            for (const room of server.rooms.values()) {
                for (const slot of room.slots) {
                    if (slot?.runner !== undefined) sim.stop(slot.runner);
                }
            }
            server = new Lobby(sim, storage, [...rooms.values()].map((room) => structuredClone(room)), () => now);
        },
    };
}

const controlPacket = "0036".repeat(6);
function race(f, mode = "race", power = 0) {
    const host = f.client();
    host.send("host", { public: false, mode, power });
    const guest = f.client();
    guest.send("join", { code: host.last("ready").code, power });
    assert.equal(guest.last("start").mode, mode);
    f.advance(3000);
    return { host, guest };
}

test("only public rooms appear in the directory and matchmaking pairs compatible peers", () => {
    const f = fixture();
    const hidden = f.client();
    hidden.send("host", { public: false, mode: "race" });
    assert.equal(f.status().rooms.length, 0);
    assert.equal(f.status().active, 1);
    const first = f.client();
    first.send("match", { course: 17, mode: "coop" });
    assert.deepEqual(f.status().rooms.map(({ course, players, joinable }) => [course, players, joinable]), [[17, 1, true]]);
    const second = f.client();
    second.send("match", { course: 20, mode: "coop", hero: 2, power: 8 });
    assert.equal(second.last("ready").code, first.last("ready").code);
    assert.equal(first.last("start").course, 17);
    assert.deepEqual(first.last("start").players[1], { hero: 2, power: 8 });
    assert.equal(f.status().rooms[0].joinable, false);
    const extra = f.client();
    extra.send("join", { code: first.last("ready").code });
    assert.equal(extra.last("error").code, "FULL");
});

test("the Rust simulation determines the race result and records exactly one win", () => {
    const f = fixture();
    const { host, guest } = race(f);
    for (let from = 1; from < 900 && !host.last("result"); from += 6) {
        f.advance(100);
        host.send("input", { from, frames: controlPacket });
        guest.send("input", { from, frames: "0000".repeat(6) });
    }
    const result = host.last("result");
    assert.ok(result?.success);
    assert.equal(result.winner, 0);
    assert.deepEqual(guest.last("result"), result);
    assert.ok(guest.last("state").x > 72);
    assert.ok(guest.last("state").progress >= 990);
    assert.equal(f.status().leaders[0].wins, 1);
    host.send("input", { from: 1, frames: controlPacket });
    assert.equal(f.status().leaders[0].wins, 1);
});

test("cooperation shares checkpoints and waits for both finishers", () => {
    const f = fixture();
    const { host, guest } = race(f, "coop", 5);
    const controls = (from) => Array.from({ length: 6 }, (_, i) => {
        const tick = from + i - 1;
        const mask = 2 | (tick % 20 < 13 ? 16 : 0) | (tick % 15 === 0 ? 32 : 0);
        return mask.toString(16).padStart(4, "0");
    }).join("");
    for (let from = 1; from < 900 && !host.last("ack")?.done; from += 6) {
        f.advance(100);
        host.send("input", { from, frames: controls(from) });
    }
    assert.ok(guest.last("checkpoint").checkpoint > 0);
    assert.equal(host.last("result"), undefined);
    for (let from = 1; from < 900 && !guest.last("result"); from += 6) {
        f.advance(100);
        guest.send("input", { from, frames: controls(from) });
    }
    assert.equal(host.last("result")?.winner, null);
    assert.equal(guest.last("result").success, true);
    assert.deepEqual(f.status().leaders, []);
});

test("session token restores game and sequence after a restart", () => {
    const f = fixture();
    const { host, guest } = race(f);
    for (let from = 1; from < 67; from += 6) {
        f.advance(100);
        host.send("input", { from, frames: controlPacket });
    }
    const before = guest.last("state").x;
    f.detach(host);
    assert.equal(guest.last("partner").online, false);
    const { code, secret } = host.last("ready");
    f.restart();
    const oldGuest = f.client({ id: guest.id, profile: guest.profile });
    const newHost = f.client();
    newHost.send("resume", { code, secret });
    assert.equal(newHost.last("ready").ack, 66);
    assert.equal(newHost.last("start").partnerOnline, true);
    assert.equal(oldGuest.last("partner").online, true);
    f.advance(100);
    newHost.send("input", { from: 67, frames: controlPacket });
    assert.equal(oldGuest.last("state").seq, 72);
    assert.notEqual(oldGuest.last("state").x, before);
    const attacker = f.client();
    attacker.send("resume", { code, secret: "e".repeat(32) });
    assert.equal(attacker.last("error").code, "EXPIRED");
});

test("the server rejects invented results, malformed input and impossible sequence jumps", () => {
    const f = fixture();
    const { host, guest } = race(f);
    host.send("input", { from: 501, frames: controlPacket });
    assert.equal(host.last("ack").seq, 0);
    assert.equal(guest.last("state"), undefined);
    host.send("input", { from: 1, frames: controlPacket });
    assert.equal(host.last("ack").retry, true);
    f.advance(100);
    host.send("input", { from: 1, frames: controlPacket });
    assert.equal(host.last("ack").seq, 6);
    host.send("finish", { ticks: 1 });
    assert.equal(host.closed[0].code, 1008);
    assert.equal(guest.last("result"), undefined);
    guest.send("input", { from: 1, frames: "ffff" });
    assert.equal(guest.closed[0].code, 1008);
    const oversized = f.client();
    oversized.raw("x".repeat(513));
    assert.equal(oversized.closed[0].code, 1003);
    assert.deepEqual(f.status().leaders, []);
});
