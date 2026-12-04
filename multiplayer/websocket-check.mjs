import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";

const address = process.env.KAIROX_WS_URL ?? "ws://127.0.0.1:8787/play";
const client = () => {
    const socket = new WebSocket(address, "kairox-play-v3");
    const profile = randomUUID().replaceAll("-", "");
    const history = [];
    socket.addEventListener("message", ({ data }) => history.push(JSON.parse(data)));
    const opened = new Promise((resolve, reject) => {
        socket.addEventListener("open", resolve, { once: true });
        socket.addEventListener("error", reject, { once: true });
    });
    return {
        socket, opened,
        send(op, fields = {}) {
            socket.send(JSON.stringify({ op, v: 3, profile, hero: 0, power: 0, course: 0, ...fields }));
        },
        async next(op, check = () => true) {
            for (let attempt = 0; attempt < 100; attempt++) {
                const result = history.find((message) => message.op === op && check(message));
                if (result) return result;
                await new Promise((resolve) => setTimeout(resolve, 50));
            }
            throw Error(`No ${op} from ${address}`);
        },
    };
};

const clients = [];
try {
    const host = client();
    clients.push(host);
    await host.opened;
    assert.equal(host.socket.protocol, "kairox-play-v3");
    host.send("host", { public: false, mode: "race" });
    const { code, secret } = await host.next("ready");
    const guest = client();
    clients.push(guest);
    await guest.opened;
    guest.send("join", { code, hero: 2, power: 7 });
    await host.next("start");
    await guest.next("start");
    await new Promise((resolve) => setTimeout(resolve, 3200));
    host.send("input", { from: 1, frames: "0002".repeat(6) });
    assert.equal((await guest.next("state")).seq, 6);
    host.socket.close();
    await guest.next("partner", (data) => !data.online);
    const restored = client();
    clients.push(restored);
    await restored.opened;
    restored.send("resume", { code, secret });
    assert.equal((await restored.next("ready")).ack, 6);
    await guest.next("partner", (data) => data.online);
    restored.send("leave");
    await guest.next("left");
    console.log("Two WebSocket clients joined, synchronized, and resumed a room.");
} finally {
    for (const { socket } of clients) socket.close();
}
