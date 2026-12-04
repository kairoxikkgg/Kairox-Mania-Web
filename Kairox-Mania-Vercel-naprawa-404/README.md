# Kairox Mania na Vercel

Strona główna to `public/index.html`. Vercel udostępnia zawartość katalogu wyjściowego bezpośrednio pod domeną, więc adres strony to `/`, a arkusz stylów jest dostępny pod `/style.css`.

## Ustawienia istniejącego projektu

W panelu Vercel otwórz **Settings → Build and Deployment**. Użyj ustawień odpowiadających repozytorium podłączonemu do tego projektu.

| Repozytorium podłączone do Vercel | Root Directory | Output Directory |
| --- | --- | --- |
| Całe repozytorium gry, zawierające `Cargo.toml` | `Kairox-Mania-Vercel` | `public` |
| Całe repozytorium gry z wdrożeniem z jego katalogu głównego | pole puste (`.`) | `Kairox-Mania-Vercel/public` |
| Osobne repozytorium zawierające już samą stronę | pole puste (`.`) | `public` |

W każdym wariancie ustaw **Framework Preset** na **Other**. Odpowiedni plik `vercel.json` ustawia katalog wyjściowy oraz pomija instalację zależności i budowanie. W **Settings → Domains** sprawdź główną domenę istniejącego projektu. Wyślij poprawiony commit na jego gałąź produkcyjną, by integracja Git uruchomiła nowe wdrożenie. Sprawdź domenę po uzyskaniu statusu **Ready**.

## Sprawdzenie przed wdrożeniem

Podgląd lokalny uruchomisz z katalogu głównego gry.

```sh
python3 -m http.server 8080 --bind 127.0.0.1 --directory Kairox-Mania-Vercel/public
```

Otwórz `http://127.0.0.1:8080/` i sprawdź stronę, obrazy oraz sekcję pobierania. Plik `/releases.json` dostarcza listę plików do pobrania. Aby opublikować wydanie, dodaj w nim obiekty w formacie `{"name":"Windows","url":"https://…"}` z adresami wydanych plików.

Strona używa kotwic, takich jak `/#online` i `/#download`. W tym wdrożeniu Vercel pliki są obsługiwane przez routing statyczny, a niezdefiniowane adresy `/api/*` zwracają 404. Gra łączy się z osobno uruchamianym serwerem Rust przez WebSocket pod ścieżką `/race` na adresie tego serwera. Instrukcja uruchomienia znajduje się w [README gry](../README.md).

[Ustawienia katalogów w Vercel](https://vercel.com/docs/builds/configure-a-build) · [Diagnostyka 404](https://vercel.com/kb/guide/why-is-my-deployed-project-giving-404)
