# KAIROX MANIA

Samodzielna platformówka 2D z kampanią na 100 aktów w 25 strefach. Pokonaj strażnika w czwartym akcie każdej strefy i odzyskaj odłamki chaosu. Każdy akt ma własny układ, wybrany z autorskich segmentów terenu i rozbudowany o odnogi, punkty kontrolne oraz ukryty odłamek.

## Wersja 1.6

- Publiczne i prywatne pokoje, matchmaking, wyścigi i kooperacja online.
- Strona pokazuje stan serwera i ranking. Nowe wersje Windows i Linux publikuje GitHub Releases.

## Wersja 1.5

- We wszystkich 100 aktach Szmaragdowego Wybrzeża pojawiły się szersze rozpadliny lub dodatkowe odcinki z kolcami. W późniejszych aktach kolce zajmują więcej miejsca, a wybrane trasy mają dodatkowe patrole. Górne odnogi pozwalają ominąć kolce w kanale i na tarasach.
- A/D steruje ruchem, spacja skokiem, E używa mocy, a X przełącza na następną moc. Ta konfiguracja działa w kampanii, online i dla gracza 1 na wspólnej klawiaturze. Pad obsługuje menu i rozgrywkę. Przycisk B cofa w menu kampanii i służy do toczenia podczas gry.
- Gra zachowuje wcześniejsze zapisy. Do wyścigu online użyj gry i serwera z tej samej wersji, aby obaj gracze mieli identyczną trasę.

## Multiplayer online

W **Online Multiplayer** wybierz wyścig lub kooperację. Utwórz publiczny pokój, przekaż znajomemu kod prywatnego pokoju lub użyj **Szybkiej gry**. **Public Rooms** pokazuje otwarte pokoje, a **Leaderboards** liczy ukończone wygrane wyścigi.

W kooperacji obaj gracze biegną tę samą trasą, korzystają ze wspólnie zdobytych punktów kontrolnych i muszą dotrzeć do mety. Po chwilowej utracie sieci gra próbuje wrócić do tego samego pokoju. Serwer trzyma miejsce przez 45 sekund.

Gdy pole **Serwer** jest puste, gra pobiera adres WSS z API strony na Vercel. Możesz też wpisać adres `wss://…/play` lub ustawić zmienną `KAIROX_SERVER`. Do grania w dwie osoby w publicznym lobby na jednym komputerze uruchom gry z osobnymi katalogami danych (`XDG_DATA_HOME` na Linuxie lub `LOCALAPPDATA` na Windows), aby każda miała własny profil.

Właściciel projektu może uruchomić publiczny serwer według [instrukcji Vercel i Cloudflare](Kairox-Mania-Vercel/README.md).

### Rozgrywka w sieci lokalnej

1. Uruchom `kairox_server` lub dotychczasowy `KAIROX_WebSocket`. Domyślny adres to `127.0.0.1:8765`.
2. Dla dwóch komputerów w tej samej sieci uruchom serwer z `--bind 0.0.0.0:8765`. W obu grach wpisz adres lokalny serwera w polu **Serwer**, np. `ws://192.168.1.20:8765/race`.
3. Wybierz **Wyścig** i **Prywatny**, utwórz pokój i podaj drugiemu graczowi kod.

### Protokół tekstowy serwera LAN

Opcjonalny subprotokół to `kairox-race-v2`. Pierwsza wiadomość to `HOST 2 <akt 0–99> <postać 0–2> <moc 0–8>` albo `JOIN 2 <kod> <postać 0–2> <moc 0–8>`. Serwer odpowiada `ROOM <kod> <miejsce 0–1>`. Po dołączeniu obu osób wysyła `START <akt> <postać G1> <moc G1> <postać G2> <moc G2>`.

Podczas gry serwer przekazuje `STATE <numer> <x> <y> <zwrot -1/1> <poza 0–25> <forma 0/1> <postęp 0–1000>`. Wiadomości `FINISH <liczba klatek>` i `OUT <liczba klatek>` kończą wyścig komunikatem `RESULT <zwycięzca 0–1> <liczba klatek>`. `LEFT` oznacza rozłączenie rywala.

## Wersja 1.3

Cała kampania rozgrywa się na Szmaragdowym Wybrzeżu. Wszystkie 100 autorskich aktów ma zielone skarpy, warstwowe skały, palmy i krajobraz nad wodą. Zatoki, kaskady, zagajniki, cyple i klify są pięcioma odmianami wybrzeża. Ta oprawa obowiązuje także w wyścigach i pojedynkach.

Aktualizacja zachowuje odblokowane akty, zapisane postacie i punkty kontrolne.

## Wersja 1.2

- Tryb Mania ma trzy niezależne sloty oraz sesję „Bez zapisu”. Istniejący postęp z wcześniejszej wersji pojawia się w pierwszym slocie. Każdy slot przechowuje postać, akty, punkty kontrolne, odłamki i ładunek superformy.
- Przed każdym aktem pojawia się plansza strefy. Enter lub A pozwala przejść od razu do rozgrywki. Postać można wybrać przy nowej kampanii, przed starciem z bossem oraz osobno dla obu graczy w wyścigu.
- **Kairox** zachowuje dziewięć mocy. Po zebraniu 600 pierścieni zmienia się na 30 sekund. W tej postaci ma zielony ogień, większą prędkość i odporność na ataki. Przytrzymaj B lub RT i wskaż kierunek, aby latać.
- **Zyrox** uderza klawiszem B lub RT. Tab / LT uruchamia formę Chaosu przy pełnym wskaźniku. W formie przytrzymaj górę i B / RT, aby rozpocząć lot, a sam przycisk techniki utrzyma lot. Tab / LT uwalnia impuls Chaosu, który zwalnia otoczenie, usuwa pobliskie pociski i rani rywali. Szmaragdy za pierwszych siedem starć z Żarnem w kampanii wydłużają formę i wzmacniają impuls. Tryb „Pojedynek” pozwala rozegrać sparing Zyroxem przeciw Kairoxowi.
- **Violetta** biega szybciej w formie podstawowej i kopie klawiszem B lub RT. Po zebraniu 200 pierścieni przekształca się na 25 sekund. Skacze wyżej, ma mocniejsze kopnięcie i teleportuje się klawiszem Tab lub LT w wybranym kierunku.
- Pierścienie znalezione na trasie zasilają licznik formy niezależnie od bieżącej liczby pierścieni. W kampanii ładunek przechodzi między aktami. Ponowne zebranie pierścieni upuszczonych po trafieniu uzupełnia osłonę, a licznik formy liczy pierścienie z trasy.

## Wersja 1.1

- Po ekranie tytułowym wybierz tryb strzałkami, lewym drążkiem lub kliknięciem. Karty pokazują animowany podgląd gry.
- **Starcia z Żarnem** pozwalają od razu wybrać każdy z 13 pojedynków. Świecący rdzeń sygnalizuje otwarcie osłony. Rekordy pojedynków zapisują się osobno od kampanii.
- **Multiplayer** to wyścig dla dwóch graczy na podzielonym ekranie. Wybierz dowolny ze 100 aktów. Wygrywa gracz, który pierwszy dotrze do wyjścia lub zostanie w wyścigu po odpadnięciu rywala.
- Na wspólnej klawiaturze gracz 2 używa strzałek, F do skoku, G do mocy, T do menu mocy, H do toczenia i V/R do zmiany mocy. Techniki i formy uruchamia przez J/U. Obsługiwane są też dwa pady. Otwarcie menu mocy zatrzymuje wyścig na czas wyboru.
- Pasy przyspieszające ułatwiają wejście w pętle. Pasek w trakcie aktu pokazuje postęp i rozmieszczenie punktów kontrolnych.

## Uruchomienie

| System | Pakiet | Uruchomienie |
| --- | --- | --- |
| Windows 10/11 x64 | `KAIROX_MANIA.exe` | Kliknij dwukrotnie, aby uruchomić bez instalacji. |
| Windows 10/11 x64 | `KAIROX_MANIA_Setup.exe` lub `KAIROX_MANIA.msi` | Uruchom jeden instalator. Gra pojawi się w menu Start. |
| Linux x86_64 | `KAIROX_MANIA-x86_64.AppImage` | Nadaj uprawnienie wykonania i uruchom plik. Wymaga glibc 2.38 lub nowszej i standardowego środowiska graficznego. Jeśli FUSE jest niedostępne, użyj flagi `--appimage-extract-and-run`. |
| Linux x86_64 | `KAIROX_MANIA-x86_64.flatpak` | `flatpak install --user ./KAIROX_MANIA-x86_64.flatpak`, potem `flatpak run io.kairox.Mania`. Wymaga środowiska `org.freedesktop.Platform//25.08`. |
| Linux x86_64 | `kairox-mania-1.5.0-1.x86_64.rpm` | `sudo dnf install ./kairox-mania-1.5.0-1.x86_64.rpm`. |
| Linux amd64 | `kairox-mania_1.5.0-1_amd64.deb` | `sudo apt install ./kairox-mania_1.5.0-1_amd64.deb`. |

Gra działa offline po uruchomieniu. Menedżer pakietów może potrzebować pobrać zależności przy pierwszej instalacji. RPM i DEB korzystają z systemowej biblioteki SDL2 i glibc 2.34 lub nowszej. Artefakty są niepodpisane.

## Sterowanie

| Działanie | Klawiatura | Pad |
| --- | --- | --- |
| Ruch | A / D w lewo i w prawo, W w górę, S w dół | Lewy drążek, D-pad |
| Skok | Spacja lub Z | A |
| Moc | E | X |
| Menu mocy | C | Y |
| Poprzednia lub następna moc | Q lub X | LB lub RB |
| Toczenie | Shift lub dół w trakcie biegu | B lub dół w trakcie biegu |
| Technika postaci | B | RT |
| Forma / Chaos | Tab | LT |
| Pauza | Esc | Start |
| Pełny ekran | F11 | Ustawienia |

W kampanii i wyścigu online dostępne są też strzałki. W lokalnym wyścigu na jednej klawiaturze strzałki należą do gracza 2.

Przytrzymaj S i naciśnij spację, aby naładować Spin Dash. Puść dół, by ruszyć. Do Drop Dash użyj skoku ponownie w powietrzu, a Kairox przyspieszy przy lądowaniu. Przytrzymaj moc i wskaż kierunek, by latać. Przy zmianie grawitacji lub teleportacji wskaż kierunek i naciśnij przycisk mocy.

Gra zapisuje odblokowane akty, czasy, odłamki, punkt kontrolny i ustawienia. Windows zapisuje dane w `%LOCALAPPDATA%\KairoxMania`, Linux w `$XDG_DATA_HOME/KairoxMania` lub `~/.local/share/KairoxMania`, a Flatpak w `~/.var/app/io.kairox.Mania/data/KairoxMania`.

## Kod źródłowy

Silnik gry jest napisany w Rust. Renderuje pixel-art w 640 × 360 i skaluje go do wybranej rozdzielczości wyjściowej. Okno, dźwięk i kontrolery obsługuje Win32 na Windows oraz SDL2 na Linuxie. Logika ma krok 1/60 sekundy. Sprite’y i pozostałe dane gry są wbudowane w plik wykonywalny.

Na Linuxie z systemową biblioteką SDL2 i Rustem uruchom:

```sh
cargo build --release --locked
target/release/kairox_mania
target/release/kairox_mania --smoke-test
cargo test --locked
target/release/kairox_server --help
target/release/kairox_mania --render-preview /tmp/kairox
```

- `tools/art.py` generuje animowane sprite’y, pakuje portrety postaci z dostarczonych grafik i tworzy atlas liter. Do ponownego wygenerowania potrzebuje Pillow, Cascadia Mono Bold i Cantarell Extra Bold. Licencje fontów są w `assets/`.
- `tools/build-windows.sh` buduje przenośny EXE oraz instalatory. Na Linuxie ustaw `KAIROX_WINDOWS_SDK` na katalog z bibliotekami CRT i Windows SDK w układzie xwin. Zainstaluj target Rust `x86_64-pc-windows-msvc` i NSIS. Możesz wskazać `KAIROX_RC` i `KAIROX_NSIS`, jeśli narzędzia są poza PATH.
- `tools/build-linux.sh` tworzy RPM, DEB i Flatpak oraz AppImage. Potrzebuje narzędzi Flatpak i środowiska 25.08. Ustaw `KAIROX_APPIMAGETOOL` oraz `KAIROX_APPIMAGE_RUNTIME`, by zbudować AppImage. Jeśli systemowy walidator ikon Flatpaka jest niedostępny, `KAIROX_LOCAL_ICON_VALIDATOR=1` użyje walidatora PNG z Pillow.
