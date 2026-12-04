const element = (id) => document.getElementById(id);

function appendText(list, text) {
    const item = document.createElement("li");
    item.textContent = text;
    list.append(item);
}

async function loadLobby() {
    const status = element("server-status");
    const rooms = element("room-list");
    const ranks = element("rank-list");
    rooms.replaceChildren();
    ranks.replaceChildren();
    try {
        const response = await fetch("/api/multiplayer", { signal: AbortSignal.timeout(4000) });
        if (!response.ok) throw new Error("Offline");
        const data = await response.json();
        status.textContent = `Serwer online · aktywni gracze: ${data.active}`;
        status.dataset.online = "true";
        const roomNames = { race: "Wyścig", coop: "Kooperacja" };
        for (const room of data.rooms) {
            appendText(rooms, `${room.code} · ${roomNames[room.mode]} · akt ${room.course + 1} · ${room.players}/2${room.joinable ? "" : " · w grze"}`);
        }
        for (const player of data.leaders) {
            appendText(ranks, `${player.name} · wygrane: ${player.wins}`);
        }
        element("room-notice").textContent = rooms.children.length ? "" : "Brak publicznych pokojów.";
        element("rank-notice").textContent = ranks.children.length ? "" : "Brak wyników.";
    } catch {
        status.textContent = "Serwer offline";
        status.dataset.online = "false";
        element("room-notice").textContent = "Lista pokojów chwilowo niedostępna.";
        element("rank-notice").textContent = "Ranking chwilowo niedostępny.";
    }
}

function addDownload(container, item, className = "btn") {
    try {
        const url = new URL(item.url);
        if (url.protocol !== "https:") return;
        const link = document.createElement("a");
        link.className = className;
        link.href = url.href;
        link.textContent = item.name;
        container.append(link);
    } catch {
        // Ignore an invalid link in the release manifest.
    }
}

async function loadRelease() {
    const links = element("links");
    try {
        const response = await fetch("/api/multiplayer?releases=1", { signal: AbortSignal.timeout(4000) });
        if (response.ok) {
            const { release } = await response.json();
            for (const item of release.files) addDownload(links, item);
            const details = element("release-info");
            details.textContent = `Najnowsze wydanie ${release.version}`;
            addDownload(details, { name: "Historia aktualizacji", url: release.url }, "secondary");
        }
    } catch {
        // The bundled manual manifest is available on static previews as well.
    }
    if (links.children.length) return;
    try {
        const response = await fetch("/releases.json");
        if (!response.ok) throw new Error("Release manifest unavailable");
        for (const item of await response.json()) addDownload(links, item);
        if (!links.children.length) element("notice").textContent = "Pobieranie będzie dostępne po opublikowaniu wydania.";
    } catch {
        element("notice").textContent = "Nie można wczytać listy wydań.";
    }
}

function scheduleLobbyRefresh() {
    setTimeout(async () => {
        if (!document.hidden) await loadLobby();
        scheduleLobbyRefresh();
    }, 30000);
}

loadLobby();
scheduleLobbyRefresh();
loadRelease();
