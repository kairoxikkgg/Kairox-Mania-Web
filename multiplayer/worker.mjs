import { DurableObject } from "cloudflare:workers";
import compiledSimulation from "./simulation.wasm";
import { Lobby } from "./lobby.mjs";

const protocol = "kairox-play-v3";

export default {
    async fetch(request, env) {
        const { pathname } = new URL(request.url);
        if (request.method !== "GET" || !["/play", "/status"].includes(pathname)) {
            return new Response("Not found", { status: 404 });
        }
        if (pathname === "/play") {
            if (request.headers.get("Upgrade")?.toLowerCase() !== "websocket") {
                return new Response("Expected WebSocket", { status: 426 });
            }
            const protocols = request.headers.get("Sec-WebSocket-Protocol")?.split(/,\s*/) ?? [];
            if (!protocols.includes(protocol)) return new Response("Unsupported protocol", { status: 400 });
        }
        return env.LOBBY.getByName("kairox-v3").fetch(request);
    },
};

export class GameLobby extends DurableObject {
    constructor(ctx, env) {
        super(ctx, env);
        const sql = ctx.storage.sql;
        sql.exec("CREATE TABLE IF NOT EXISTS rooms (code TEXT PRIMARY KEY, data TEXT NOT NULL)");
        sql.exec("CREATE TABLE IF NOT EXISTS scores (profile TEXT PRIMARY KEY, name TEXT NOT NULL, wins INT NOT NULL)");
        sql.exec("CREATE TABLE IF NOT EXISTS results (id TEXT PRIMARY KEY)");
        // Rust's wasm32-unknown-unknown module has no runtime imports.
        const sim = new WebAssembly.Instance(compiledSimulation, {}).exports;
        const storage = {
            save: (room) => sql.exec("INSERT OR REPLACE INTO rooms VALUES (?, ?)", room.code, JSON.stringify(room)),
            remove: (code) => sql.exec("DELETE FROM rooms WHERE code = ?", code),
            record: (id, profile, name) => ctx.storage.transactionSync(() => {
                const insert = sql.exec("INSERT OR IGNORE INTO results VALUES (?)", id);
                if (insert.rowsWritten === 1) {
                    sql.exec("INSERT INTO scores VALUES (?, ?, 1) ON CONFLICT(profile) DO UPDATE SET wins = wins + 1", profile, name);
                }
            }),
            leaders: () => sql.exec("SELECT name, wins FROM scores ORDER BY wins DESC, name LIMIT 10").toArray(),
        };
        const records = sql.exec("SELECT data FROM rooms").toArray().map(({ data }) => JSON.parse(data));
        this.lobby = new Lobby(sim, storage, records);
        const sockets = ctx.getWebSockets();
        const live = new Set(sockets.map((socket) => socket.deserializeAttachment()?.id));
        for (const room of records) {
            let orphaned = false;
            for (const slot of room.slots) {
                if (slot?.connection && !live.has(slot.connection)) {
                    slot.connection = null;
                    slot.offlineAt = Date.now();
                    orphaned = true;
                }
            }
            if (orphaned) this.lobby.persist(room);
        }
        for (const socket of sockets) {
            if (!this.attach(socket)) socket.close(1013, "Server full");
        }
    }

    attach(socket) {
        const session = socket.deserializeAttachment();
        return session && this.lobby.attach(session.id, session.ip,
            (message) => socket.send(message), (code, reason) => socket.close(code, reason));
    }

    fetch(request) {
        if (new URL(request.url).pathname === "/status") {
            return Response.json(this.lobby.directory(), { headers: { "Cache-Control": "no-store" } });
        }
        const [client, server] = Object.values(new WebSocketPair());
        this.ctx.acceptWebSocket(server);
        server.serializeAttachment({ id: crypto.randomUUID(), ip: request.headers.get("CF-Connecting-IP") ?? "local" });
        if (!this.attach(server)) server.close(1013, "Server full");
        return new Response(null, { status: 101, webSocket: client,
            headers: { "Sec-WebSocket-Protocol": protocol } });
    }

    webSocketMessage(socket, packet) {
        const client = this.lobby.clients.get(socket.deserializeAttachment()?.id);
        if (client) this.lobby.handle(client, packet);
    }

    webSocketClose(socket) {
        this.lobby.detach(socket.deserializeAttachment()?.id);
    }

    webSocketError(socket) {
        this.lobby.detach(socket.deserializeAttachment()?.id);
    }
}
