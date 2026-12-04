const noStore = { "Cache-Control": "no-store" };

function jsonResponse(data, status = 200, headers = noStore) {
    const body = JSON.stringify(data);
    return new Response(body, {
        status,
        headers: {
            "Content-Type": "application/json; charset=utf-8",
            "Content-Length": String(Buffer.byteLength(body)),
            ...headers,
        },
    });
}

function backendOrigin(setting) {
    try {
        const url = new URL(setting);
        if (url.protocol === "https:" && !url.username && !url.password &&
            url.pathname === "/" && !url.search && !url.hash) return url;
    } catch {
        // An unset origin reports the backend as unconfigured.
    }
    return null;
}

async function releaseInfo() {
    const repo = process.env.KAIROX_RELEASE_REPO ??
        `${process.env.VERCEL_GIT_REPO_OWNER ?? ""}/${process.env.VERCEL_GIT_REPO_SLUG ?? ""}`;
    if (!/^[a-z0-9_.-]+\/[a-z0-9_.-]+$/i.test(repo)) return jsonResponse({ release: null }, 404);
    try {
        const response = await fetch(`https://api.github.com/repos/${repo}/releases/latest`, {
            headers: { Accept: "application/vnd.github+json" },
            signal: AbortSignal.timeout(2500),
        });
        if (!response.ok) return jsonResponse({ release: null }, response.status === 404 ? 404 : 502);
        const latest = await response.json();
        const files = [
            ["Windows", "KAIROX_MANIA.exe"],
            ["Linux", "KAIROX_MANIA-linux-x86_64.tar.gz"],
        ].flatMap(([name, filename]) => {
            const asset = latest.assets.find((item) => item.name === filename);
            return asset ? [{ name, url: asset.browser_download_url }] : [];
        });
        return jsonResponse({ release: {
            version: latest.tag_name, date: latest.published_at, url: latest.html_url, files,
        } }, 200, { "Cache-Control": "public, s-maxage=300, stale-while-revalidate=900" });
    } catch {
        return jsonResponse({ release: null }, 502);
    }
}

export default {
    async fetch(request) {
        if (request.method !== "GET") {
            return jsonResponse({ error: "METHOD_NOT_ALLOWED" }, 405, { ...noStore, Allow: "GET" });
        }
        const params = new URL(request.url).searchParams;
        if (params.get("releases") === "1") return releaseInfo();
        const origin = backendOrigin(process.env.KAIROX_MULTIPLAYER_ORIGIN);
        if (!origin) return jsonResponse({ online: false, error: "SERVER_UNCONFIGURED" }, 503);
        const websocket = `wss://${origin.host}/play`;
        if (params.get("config") === "1") return jsonResponse({ websocket, protocol: 3 });
        try {
            const response = await fetch(new URL("/status", origin), {
                signal: AbortSignal.timeout(2500),
                redirect: "error",
            });
            if (response.ok) {
                const { online, active, rooms, leaders } = await response.json();
                if (online === true && Number.isInteger(active) && Array.isArray(rooms) && Array.isArray(leaders)) {
                    return jsonResponse({ online, active, rooms, leaders, websocket }, 200,
                        { "Cache-Control": "public, s-maxage=10, stale-while-revalidate=10" });
                }
            }
        } catch {
            // The frontend distinguishes an unavailable game server from an empty lobby.
        }
        return jsonResponse({ online: false, error: "SERVER_UNAVAILABLE" }, 503);
    },
};
