# Kairox Mania na Vercel

Strona główna jest pod `/`. Vercel serwuje pliki strony i API `/api/multiplayer`. Gra utrzymuje połączenie WSS bezpośrednio z Cloudflare Workers na `/play`. Jeden SQLite Durable Object obsługuje pokoje i zapisuje ranking, więc wdrożenie korzysta z pamięci i bazy Cloudflare dostępnych w planie Free.

## 1. Uruchom serwer multiplayer

Zachowaj w repozytorium gry foldery `multiplayer` oraz `src`. Serwer kompiluje fizykę istniejącej gry z tych samych źródeł. Pierwsze wdrożenie możesz uruchomić z katalogu głównego gry.

```sh
rustup target add wasm32-unknown-unknown
bash multiplayer/build.sh
npx --yes wrangler@4 login
npx --yes wrangler@4 deploy --config multiplayer/wrangler.toml
```

Użyj Workers Free i zachowaj adres HTTPS zakończony na `.workers.dev`, który pokaże Wrangler. Sprawdź, czy `/status` pod tym adresem zwraca `online: true`. Serwer działa po wyłączeniu komputera w granicach darmowych limitów.

### Wdrożenia z GitHuba

Połącz istniejący projekt Vercel z gałęzią produkcyjną GitHub. Plik `.github/workflows/multiplayer.yml` testuje obie części i wdraża serwer po zmianach na `main`. Aby włączyć publikację Worker, dodaj `CLOUDFLARE_ACCOUNT_ID` i `CLOUDFLARE_API_TOKEN` w GitHub **Settings → Secrets and variables → Actions**. Wygeneruj token z uprawnieniem **Edit Cloudflare Workers** dla własnego konta. Wartości sekretów pozostają w ustawieniach GitHuba.

## 2. Ustaw istniejący projekt Vercel

W **Settings → Build and Deployment** wybierz **Framework Preset → Other**. Ustaw **Root Directory** i **Output Directory** zależnie od zawartości repozytorium.

| Repozytorium połączone z Vercel | Root Directory | Output Directory |
| --- | --- | --- |
| Cała gra z folderem `Kairox-Mania-Vercel` | `Kairox-Mania-Vercel` | `public` |
| Cała gra wdrażana z katalogu głównego | puste (`.`) | `Kairox-Mania-Vercel/public` |
| Osobne repozytorium zawierające samą stronę | puste (`.`) | `public` |

W **Settings → Environment Variables** dodaj `KAIROX_MULTIPLAYER_ORIGIN` z adresem HTTPS Worker, bez końcówki `/status` lub `/play`. Następnie wykonaj nowe wdrożenie poprawionego commitu. W szczegółach **Production** sprawdź, czy domena `kairox-mania-web.vercel.app` wskazuje na bieżące wdrożenie.

Na głównej domenie sprawdź trzy adresy.

- `/` wyświetla stronę.
- `/api/multiplayer?config=1` zwraca adres `wss://…/play` dla gry.
- `/api/multiplayer` zwraca stan serwera, aktywnych graczy, publiczne pokoje i ranking.

## 3. Wydania gry

Po wypchnięciu tagu wersji, np. `v1.6.0`, `.github/workflows/releases.yml` testuje i buduje pliki na Windows x64 i Linux x86_64, a potem publikuje je w GitHub Releases. Strona automatycznie wyświetla najnowsze wydanie i link do historii. Jeżeli Vercel publikuje stronę z osobnego repozytorium, ustaw `KAIROX_RELEASE_REPO` na `właściciel/repozytorium-gry`. Repozytorium wydań musi być publiczne, aby strona mogła odczytać je bez tokenu.

Ręczne linki HTTPS możesz też dodać do `public/releases.json`. Wydanie Linux w archiwum `.tar.gz` wymaga systemowego SDL2. Po rozpakowaniu uruchom `./kairox_mania`.

## Test lokalny

```sh
cargo test --locked --all-targets
bash multiplayer/build.sh
node --test multiplayer/*.test.mjs
npx --yes wrangler@4 dev --local --config multiplayer/wrangler.toml
```

W drugim terminalu uruchom `node multiplayer/websocket-check.mjs`. Do ręcznego sprawdzenia w grze ustaw `KAIROX_SERVER=ws://127.0.0.1:8787/play`. Na Linuksie bez targetu Wasm możesz sprawdzić tę samą symulację przez Node 26 i natywną bibliotekę.

```sh
rustc --edition 2024 -O --crate-type cdylib multiplayer/sim.rs -o /tmp/libkairox-simulation.so
KAIROX_TEST_SIM_LIBRARY=/tmp/libkairox-simulation.so node multiplayer/lobby.test.mjs
node multiplayer/vercel.test.mjs
```

## Darmowe limity

Vercel Hobby obsługuje WebSocket, jednak pojedyncze połączenie kończy się po maksymalnie 300 sekundach, a kolejne może trafić do innej instancji. Dłuższe mecze korzystają z WSS na Cloudflare i wznawiają połączenie po utracie łączności. Backend liczy wyniki z wejść gracza i zapisuje je raz na rozegrany wyścig. Ranking dotyczy pseudonimowych profili urządzeń.

Cloudflare Free udostępnia m.in. 100 000 rozliczanych żądań Durable Objects dziennie, 13 000 GB-s dziennie i 100 000 zapisów wierszy SQLite dziennie. Przy rozliczeniach wiadomości WebSocket przychodzące mają przelicznik 20:1. Osiągnięcie limitu może przerwać dostępność do północy UTC. Monitoruj zużycie w panelach obu usług.

[Limity Vercel](https://vercel.com/docs/functions/limitations) · [WebSocket na Vercel](https://vercel.com/docs/functions/websockets) · [Limity Durable Objects](https://developers.cloudflare.com/durable-objects/platform/pricing/) · [Konfiguracja Vercel](https://vercel.com/docs/builds/configure-a-build)
