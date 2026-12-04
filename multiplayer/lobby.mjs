const VERSION = 3;
const ALPHABET = "23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
const TOKEN = /^[0-9a-f]{32}$/;
const CODE = /^[2-9A-HJ-NP-Z]{6}$/;
const ROOM_LIMIT = 24;
const PEER_LIMIT = 64;
const MATCH_MS = 20 * 60_000;
const WAIT_MS = 15 * 60_000;
const RESUME_MS = 45_000;
const SAVE_MS = 6_000;

const integer = (value, min, max) => Number.isInteger(value) && value >= min && value <= max;
const modeValid = (mode) => mode === "race" || mode === "coop";
const pilot = (profile) => `Pilot-${profile.slice(-8).toUpperCase()}`;
const token = () => crypto.randomUUID().replaceAll("-", "");

function roomCode() {
    const bytes = crypto.getRandomValues(new Uint8Array(6));
    return Array.from(bytes, (byte) => ALPHABET[byte & 31]).join("");
}

function member(player, connection) {
    return {
        ...player, connection, secret: token(), offlineAt: null,
        seq: 0, checkpoint: 0, outcome: 0, history: [],
    };
}

function decodeFrames(frames) {
    if (typeof frames !== "string" || !/^(?:[01][0-9a-f]{3}){1,6}$/.test(frames)) return null;
    return frames.match(/.{4}/g).map((word) => Number.parseInt(word, 16));
}

function identity(message) {
    const { hero, power, profile } = message;
    return integer(hero, 0, 2) && integer(power, 0, 8) && typeof profile === "string" && TOKEN.test(profile)
        ? { hero, power, profile }
        : null;
}

export class Lobby {
    constructor(simulation, storage, records = [], now = () => Date.now()) {
        this.sim = simulation;
        this.storage = storage;
        this.clock = now;
        this.rooms = new Map();
        this.clients = new Map();
        this.nextSweep = 0;
        for (const room of records) this.rooms.set(room.code, room);
        // Runners are created lazily when input arrives after a runtime restart.
    }

    attach(id, ip, send, close) {
        this.sweep(true);
        if (this.clients.size >= PEER_LIMIT ||
            [...this.clients.values()].filter((client) => client.ip === ip).length >= 8) return null;
        const client = { id, ip, send, close, opened: this.clock(), allowance: 24, activity: this.clock() };
        for (const room of this.rooms.values()) {
            const seat = room.slots.findIndex((slot) => slot?.connection === id);
            if (seat !== -1) {
                client.room = room.code;
                client.seat = seat;
                break;
            }
        }
        this.clients.set(id, client);
        return client;
    }

    detach(id, permanent = false) {
        const client = this.clients.get(id);
        if (!client) return;
        this.clients.delete(id);
        const room = this.rooms.get(client.room);
        const slot = room?.slots[client.seat];
        if (slot?.connection !== id) return;
        if (permanent && !room.result) {
            this.remove(room, id);
            return;
        }
        slot.connection = null;
        slot.offlineAt = this.clock();
        this.persist(room);
        this.broadcast(room, { op: "partner", online: false });
    }

    send(client, data) {
        if (!client) return;
        try {
            client.send(JSON.stringify(data));
        } catch {
            // A closing transport is also handled by its close/error callback.
        }
    }

    broadcast(room, message, except) {
        for (const slot of room.slots) {
            const id = slot?.connection;
            if (id && id !== except) this.send(this.clients.get(id), message);
        }
    }

    drop(client, code, reason) {
        this.detach(client.id);
        try { client.close(code, reason); } catch {}
    }

    persist(room) {
        room.saved = this.clock();
        this.storage.save({
            ...room,
            slots: room.slots.map((slot) => {
                if (!slot) return null;
                const { runner, ...data } = slot;
                return data;
            }),
        });
    }

    remove(room, except) {
        this.rooms.delete(room.code);
        this.storage.remove(room.code);
        this.broadcast(room, { op: "left" }, except);
        for (const slot of room.slots) {
            if (slot?.runner !== undefined) this.sim.stop(slot.runner);
            const client = this.clients.get(slot?.connection);
            if (client) {
                client.room = undefined;
                client.seat = undefined;
            }
        }
    }

    sweep(force = false) {
        const now = this.clock();
        if (!force && now < this.nextSweep) return;
        this.nextSweep = now + 1000;
        for (const room of this.rooms.values()) {
            const expires = room.finishedAt ? room.finishedAt + RESUME_MS :
                room.started ? room.started + MATCH_MS : room.opened + WAIT_MS;
            if (now >= expires || room.slots.some((slot) => slot?.offlineAt != null && now - slot.offlineAt >= RESUME_MS)) {
                this.remove(room);
            }
        }
        for (const client of this.clients.values()) {
            if (!client.room && now - client.opened > 12_000) this.drop(client, 1008, "Lobby timeout");
        }
    }

    directory() {
        this.sweep();
        let active = 0;
        const rooms = [];
        for (const room of this.rooms.values()) {
            if (room.finishedAt) continue;
            const players = room.slots.filter((slot) => this.clients.has(slot?.connection)).length;
            active += players;
            if (room.public && players > 0) {
                rooms.push({ code: room.code, course: room.course, mode: room.mode, players, joinable: !room.started && players === 1 });
            }
        }
        return { online: true, active, rooms, leaders: this.storage.leaders() };
    }

    handle(client, packet) {
        this.sweep();
        if (!this.clients.has(client.id)) return;
        const now = this.clock();
        client.allowance = Math.min(24, client.allowance + (now - client.activity) * 0.022);
        client.activity = now;
        if (client.allowance < 1) {
            this.drop(client, 1008, "Too many messages");
            return;
        }
        client.allowance--;
        let message;
        if (typeof packet === "string" && packet.length <= 512) {
            try { message = JSON.parse(packet); } catch {}
        }
        if (!message || Array.isArray(message) || typeof message !== "object") {
            this.drop(client, 1003, "Invalid Kairox message");
            return;
        }
        const { op } = message;
        if (op === "pulse") {
            this.send(client, { op: "pong" });
            return;
        }
        if (!client.room) {
            const error = this.enter(client, message);
            if (error) this.send(client, { op: "error", code: error });
            return;
        }
        const room = this.rooms.get(client.room);
        if (op === "leave") {
            this.detach(client.id, true);
            try { client.close(1000, "Left room"); } catch {}
        } else if (op === "input") {
            this.input(room, client, message, now);
        } else {
            this.drop(client, 1008, "Invalid room action");
        }
    }

    enter(client, message) {
        if (message.v !== VERSION) return "VERSION";
        const { op, course, mode, code, secret } = message;
        if (op === "list") {
            const { active, rooms, leaders } = this.directory();
            this.send(client, { op: "list", active, rooms, leaders });
            return;
        }
        if (op === "resume") {
            if (typeof code !== "string" || !CODE.test(code) || typeof secret !== "string" || !TOKEN.test(secret)) return "INVALID";
            const room = this.rooms.get(code);
            const seat = room?.slots.findIndex((slot) => slot?.secret === secret);
            if (seat === undefined || seat < 0) return "EXPIRED";
            const slot = room.slots[seat];
            const old = this.clients.get(slot.connection);
            if (old && old.id !== client.id) {
                this.clients.delete(old.id);
                try { old.close(1008, "Session resumed"); } catch {}
            }
            slot.connection = client.id;
            slot.offlineAt = null;
            this.bind(room, client, seat);
            this.broadcast(room, { op: "partner", online: true }, client.id);
            return;
        }
        const player = identity(message);
        if (!player) return "INVALID";
        if (op === "join") {
            if (typeof code !== "string" || !CODE.test(code)) return "INVALID";
            const room = this.rooms.get(code);
            if (!room || !this.clients.has(room.slots[0].connection)) return "NO_ROOM";
            return this.join(room, client, player);
        }
        if (!integer(course, 0, 99) || !modeValid(mode)) return "INVALID";
        if (op === "match") {
            const room = [...this.rooms.values()].find((entry) =>
                entry.mode === mode && entry.public && !entry.started &&
                entry.slots[0].profile !== player.profile && this.clients.has(entry.slots[0].connection));
            return room ? this.join(room, client, player) : this.host(client, player, course, mode, true);
        }
        if (op !== "host" || typeof message.public !== "boolean") return "INVALID";
        return this.host(client, player, course, mode, message.public);
    }

    host(client, player, course, mode, isPublic) {
        if (this.rooms.size >= ROOM_LIMIT) return "CAPACITY";
        let code;
        do { code = roomCode(); } while (this.rooms.has(code));
        const room = { code, course, mode, public: isPublic, opened: this.clock(),
            slots: [member(player, client.id), null], started: 0, finishedAt: 0,
            checkpoint: 0, result: null };
        this.rooms.set(code, room);
        this.bind(room, client, 0);
    }

    join(room, client, player) {
        if (room.started || room.slots[1]) return "FULL";
        if (room.slots[0].profile === player.profile) return "SAME_PLAYER";
        room.slots[1] = member(player, client.id);
        room.started = this.clock() + 3000;
        this.bind(room, client, 1);
        this.send(this.clients.get(room.slots[0].connection), this.startMessage(room, 0));
    }

    startMessage(room, seat) {
        return { op: "start", course: room.course, mode: room.mode,
            countdown: Math.max(0, room.started - this.clock()), checkpoint: room.checkpoint,
            partnerOnline: this.clients.has(room.slots[1 - seat].connection),
            players: room.slots.map(({ hero, power }) => ({ hero, power })) };
    }

    bind(room, client, seat) {
        client.room = room.code;
        client.seat = seat;
        const slot = room.slots[seat];
        this.persist(room);
        this.send(client, { op: "ready", code: room.code, seat, secret: slot.secret, ack: slot.seq, done: slot.outcome !== 0 });
        if (room.started) this.send(client, this.startMessage(room, seat));
        const other = room.slots[1 - seat];
        if (room.result) this.send(client, room.result);
        else if (other?.frame) this.send(client, other.frame);
    }

    runner(room, slot) {
        if (slot.runner !== undefined) return slot.runner;
        slot.runner = this.sim.start(room.course, slot.hero, slot.power);
        for (const [checkpoint, frames] of slot.history) {
            for (const mask of decodeFrames(frames)) this.sim.tick(slot.runner, mask, checkpoint);
        }
        return slot.runner;
    }

    input(room, client, message, now) {
        const frames = decodeFrames(message.frames);
        const { from } = message;
        const slot = room?.slots[client.seat];
        if (!frames || !integer(from, 1, MATCH_MS * 0.06 + 60) || !slot || !room.started) {
            this.drop(client, 1008, "Invalid input");
            return;
        }
        if (room.result || slot.outcome !== 0) return;
        if (from !== slot.seq + 1) {
            this.send(client, { op: "ack", seq: slot.seq, retry: true });
            return;
        }
        // Limit simulation speed to the server clock, including after reconnect.
        if (from + frames.length - 1 > Math.max(0, (now - room.started) * 0.06) + 2) {
            this.send(client, { op: "ack", seq: slot.seq, retry: true });
            return;
        }
        const runner = this.runner(room, slot);
        const checkpoint = room.checkpoint;
        let consumed = 0;
        for (const mask of frames) {
            slot.outcome = this.sim.tick(runner, mask, checkpoint);
            consumed++;
            if (slot.outcome !== 0) break;
        }
        slot.history.push([checkpoint, message.frames.slice(0, consumed * 4)]);
        slot.seq += consumed;
        slot.checkpoint = this.sim.snapshot(runner, 7);
        const field = (index) => this.sim.snapshot(runner, index);
        slot.frame = { op: "state", seq: slot.seq, x: field(0), y: field(1), face: field(2),
            pose: field(3), form: field(4) === 1, progress: field(5), power: field(6), animation: Math.max(0, field(9)) };
        this.send(client, { op: "ack", seq: slot.seq, from, checkpoint, done: slot.outcome !== 0 });
        this.broadcast(room, slot.frame, client.id);

        const newCheckpoint = room.mode === "coop" && slot.checkpoint > room.checkpoint;
        if (newCheckpoint) {
            room.checkpoint = slot.checkpoint;
            this.broadcast(room, { op: "checkpoint", checkpoint: room.checkpoint });
        }
        if (slot.outcome !== 0) {
            this.finish(room, client.seat, field(8));
            this.persist(room);
        } else if (newCheckpoint || now - room.saved >= SAVE_MS) {
            this.persist(room);
        }
    }

    finish(room, seat, ticks) {
        const slot = room.slots[seat];
        const coop = room.mode === "coop";
        if (coop && slot.outcome === 1 && room.slots[1 - seat].outcome !== 1) return;
        const winner = coop ? null : slot.outcome === 1 ? seat : 1 - seat;
        room.finishedAt = this.clock();
        room.result = { op: "result", winner, success: slot.outcome === 1, ticks };
        if (!coop && slot.outcome === 1) {
            this.storage.record(room.code + ":" + room.started, slot.profile, pilot(slot.profile), ticks);
        }
        this.broadcast(room, room.result);
        for (const member of room.slots) {
            if (member.runner !== undefined) {
                this.sim.stop(member.runner);
                delete member.runner;
            }
            member.history = [];
        }
    }
}
