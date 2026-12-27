# DeltaUI

Niezależny konfigurator klawiatury dla Windows 10/11 x64, napisany w Rust.
Umożliwia edycję przypisań klawiszy, oświetlenia RGB, makr i Key Priority oraz
eksport i import ustawień. Wersja standardowa obsługuje zgodne klawiatury o
identyfikatorach USB VID `342D`, PID `E40F`, z układem ANSI. Inne klawiatury
wymagają osobnej definicji urządzenia i wariantu kompilacji.

## Uruchomienie

Po kompilacji uruchom `bin\DeltaUI.exe`. Repozytorium zawiera kod źródłowy;
pliki EXE i katalog `bin` nie są częścią źródeł. Do działania potrzebny jest zbudowany plik EXE oraz wymagane biblioteki systemowe.
Kompilacja MSVC importuje `VCRUNTIME140.dll`; na czystym Windows może być potrzebny
oficjalny Microsoft Visual C++ Redistributable x64. Program tworzy własne okno Win32, rysuje interfejs w Rust i komunikuje
się z klawiaturą przez systemowy interfejs HID. Nie wymaga przeglądarki, WebView,
internetu ani .NET.

## Obsługa

1. Podłącz przez USB jedną obsługiwaną klawiaturę i zamknij inne konfiguratory klawiatury. Program odczyta aktywny profil w tle. „Offline preview” oznacza dane przykładowe. Aby ponowić odczyt, kliknij ikonę odświeżania lub Home → Read.
2. Przed edycją wybierz Export. Plik .delta obejmuje zapisany na klawiaturze wybrany profil i wszystkie 10 wspólnych makr. Import wymaga potwierdzenia i przywraca ustawienia profilu, palety RGB, obie warstwy przypisań (również skróty i przypisania makr), powtórzenia oraz Key Priority i makra. Zmiana wspólnych makr wpływa też na inne profile. Niezapisane edycje w aplikacji są odrzucane przy imporcie. Wszystkie importowane zmiany są walidowane przed zapisem USB; nieznane pola urządzenia pozostają bez zmian. Program zapisuje tylko zmienione sekcje, zachowując grupy raportów wymagane przez firmware. Ponowny import identycznych danych nie wykonuje zapisów. Język aplikacji pozostaje w osobnym pliku `.deltaui-settings`. Przerwanie zapisu może pozostawić część zmian na urządzeniu.
3. Lista Current Profile wczytuje profil do edycji. Aby aktywować go sprzętowo, wybierz Home → Activate profile. Zapis działa tylko na aktywnym profilu. Ctrl+S lub przycisk zapisu zatwierdza zmiany ze wszystkich zakładek. Aplikacja porównuje dane urządzenia ze stanem sprzed edycji i odczytuje zapisane sekcje ponownie.
4. W Lighting podgląd odtwarza przybliżone animacje efektów, niezależnie od firmware’u i bez zapisu USB. Odświeża się tylko na aktywnej zakładce Lighting, z ograniczoną częstotliwością; Trail i Reactive reagują na klawisze w oknie programu. Solid color i Custom effect pozostają statyczne. W Assignment zaznacz klawisz na białej klawiaturze, wybierz kategorię i funkcję. Fn1 przełącza drugą warstwę. W Lighting wybierz Custom effect i Cust1–Cust5. Kliknięcie wybiera jeden klawisz, a przeciągnięcie lewym przyciskiem myszy po klawiaturze zaznacza klawisze prostokątem, jak na pulpicie. Shift + kliknięcie dodaje klawisz do zaznaczenia; Shift + przeciągnięcie dodaje cały obszar. Wybrany kolor (paleta, próbki lub pola RGB) stosuje się do wszystkich zaznaczonych klawiszy. Kliknięcie pustego miejsca na klawiaturze czyści zaznaczenie. Przed pierwszym zaznaczeniem domyślnie edytowany jest klawisz A.
5. W Macro okrągły przycisk rozpoczyna nagrywanie w oknie programu. Po zwolnieniu klawiszy kliknij kwadrat. Utrata fokusu anuluje bieżące nagranie. Przycisk ze znakiem wyboru stosuje edycję zdarzenia. Dyskietka zapisuje zmiany na urządzeniu. Limit wynosi 80 zdarzeń i 32767 ms opóźnienia na zdarzenie. Akcje myszy można przypisać bezpośrednio w Assignment. Format zapisu makr obsługiwany przez projekt obejmuje zdarzenia klawiatury.
6. W Key Priority wybierz grupę, dwa różne klawisze, priorytet i stan przełącznika. Limit wynosi 20 grup. Kółko myszy przewija grupy, zdarzenia makra i długie listy. Pola liczbowe przyjmują wpisaną wartość po Enter lub kliknięciu innego elementu. Esc anuluje wpis.

## Ustawienia aplikacji

Ustawienia wyglądu pozwalają wybrać jasny lub ciemny motyw i jeden z sześciu pastelowych akcentów. Są przechowywane lokalnie w HKCU, bez zmieniania pliku ustawień klawiatury lub kolorów RGB wysyłanych do sprzętu.

Zmiana widoku, kategorii i głównych opcji wykorzystuje krótkie płynne przejście. Przy wyłączonych animacjach systemu Windows przejścia widoków są natychmiastowe.

Wybierz język, częstotliwość odpytywania i eliminację drgań, a następnie kliknij
**Zastosuj zmiany**. Język zmienia się od razu i jest zapamiętywany na tym koncie
Windows. Ustawienia USB są zapisywane na aktywnym profilu. Plik
`.deltaui-settings` zawiera wyłącznie te trzy wartości. Import i przywrócenie
wartości domyślnych wczytują je do formularza, gdzie można je sprawdzić przed
zastosowaniem. Przywracany język pochodzi z ostatniego uruchomienia instalatora,
które zapisało wybór.

## Instalator Windows

Instalator Windows x64 będzie dostępny na [stronie wydań projektu](../../releases) po publikacji pierwszego wydania. Po wykryciu
istniejącej instalacji proponuje naprawę, odinstalowanie lub reinstalację. Domyślnie
zachowuje eksporty `.delta` w katalogu programu.

Aby zbudować instalator ze źródeł, uruchom najpierw `build.cmd`. Następnie w
konsoli **x64 Native Tools Command Prompt for Visual Studio** uruchom
`build-installer.cmd`. Wymagany jest NSIS 3.11 lub nowszy z `makensis.exe`
w `PATH`. Skrypt przełącza narzędzia C++ na x86, aby zbudować moduł dla
standardowego instalatora NSIS. Instalowana aplikacja pozostaje x64, a instalator
odrzuca 32-bitowy Windows. Wynikiem jest `bin/DeltaUI-Setup.exe`.

## Kompilacja

Wymagany jest Windows x64, Rust z Cargo oraz linker i narzędzia zasobów Windows.
Dla toolchainu MSVC zainstaluj Visual Studio Build Tools z komponentami C++
i Windows SDK. Toolchain GNU wymaga odpowiednich narzędzi MinGW, w tym `windres`.
W katalogu projektu uruchom:

```powershell
.\build.cmd
```

Skrypt uruchamia testy, buduje wydanie i kopiuje je do `bin/DeltaUI.exe`.
Pierwszy build potrzebuje internetu do pobrania zależności kompilacji (`winres`
i zależności przechodnich). Wersje są ustalone w `Cargo.lock`. Po pobraniu
zależności można używać `.\build.cmd --offline`. Sam program działa offline.
Skrypt używa Cargo z PATH; nie uruchamia automatycznie toolchainu z katalogu TEMP.
Instalator zawsze przebudowuje standardowy EXE ze źródeł. Szczegóły w
[bezpiecznej kompilacji i weryfikacji](docs/BUILD_SECURITY.md).

Bez skryptu:

```powershell
cargo test --locked
cargo build --locked --release
```

Wtedy EXE znajdziesz w `target/release/DeltaUI.exe`.

## Mapa projektu i testowanie

- `src/main.rs`, `win.rs` i `draw.rs` odpowiadają za okno, obsługę komunikatów i bufory rysowania.
- `src/view.rs`, `model.rs`, `input.rs` i `matrix.rs` zawierają układ, stan, sterowanie i mapę ANSI.
- `src/keyboards/` zawiera definicję urządzenia i mapę Delty. `examples/custom_keyboard.rs` jest szablonem własnego wariantu kompilacji.
- `src/hid.rs`, `protocol.rs` i `editor.rs` obsługują USB, format kopii i edycję ustawień.
- `cargo test --locked --offline` uruchamia testy bez zapisu do klawiatury.
- `cargo test --release native_render -- --ignored --nocapture` generuje obrazy kontrolne w katalogu tymczasowym delta-frames i mierzy czas rysowania menu.
- `cargo test connected_keyboard -- --ignored --nocapture` odczytuje rzeczywiste urządzenie bez zapisu ustawień.
- `legacy` zawiera starszą wersję C#, a `legacy/web` poprzedni wariant przeglądarkowy. Oba są poza kompilacją natywnego EXE.

Testy domyślne używają transportu w pamięci, sprawdzają też natywne okno i UI.
Testy oznaczone `ignored` uruchamia się osobno. Test odczytu sprzętu wysyła żądania
HID, ale nie zapisuje ustawień i nie aktywuje profilu. Test renderowania zapisuje
obrazy w katalogu tymczasowym systemu.

## Gdy coś nie działa

| Objaw | Co zrobić |
| --- | --- |
| Offline preview | To przykładowy profil. Podłącz wspierany model po USB, zamknij inne konfiguratory klawiatury i ponów Read. |
| Wiele urządzeń | Pozostaw podłączoną jedną pasującą klawiaturę. |
| Zapis zablokowany | Aktywuj edytowany profil. Jeśli stan urządzenia się zmienił, ponownie wykonaj Read. |
| Błąd w trakcie zapisu | Część zmian mogła już zostać zapisana. Odczytaj stan przed kolejną próbą. |
| Cargo nie pobiera zależności | Przy pierwszym buildzie pomiń `--offline` i sprawdź połączenie. |
| Brak linkera lub błędy zasobów | Doinstaluj narzędzia C++/Windows SDK dla MSVC albo odpowiedni MinGW dla GNU. |

## Wkład w projekt i prywatne pliki

Zmiany proponuj przez fork i pull request. Opisz problem, zachowanie po zmianie
i wykonane sprawdzenia. Przy obsłudze kolejnej klawiatury skorzystaj z
[instrukcji portowania](docs/ADDING_KEYBOARDS.md) i zaznacz, co sprawdzono na sprzęcie.

`.gitignore` pomija m.in. pliki środowiskowe, klucze prywatne, lokalne dane narzędzi,
wyniki kompilacji, kopie `.delta`, logi i przechwycenia urządzenia. Makra i profile
mogą zawierać prywatny tekst. Przed commitem zawsze sprawdź `git diff --cached`;
`.gitignore` nie wykrywa sekretów wpisanych do kodu i nie usuwa już śledzonych plików.

## Licencja

Prawa do oryginalnego materiału projektu są zastrzeżone na rzecz Gniewomira
Makowskiego w zakresie przysługujących mu praw. [LICENSE](LICENSE) wskazuje
pełne warunki DSL 1.1:

| Warunki | Do czego służą |
| --- | --- |
| [DSL Community](licenses/Community.md) | Bezpłatne korzystanie z aplikacji do konfiguracji klawiatury, także w pracy. Profile, RGB, makra oraz import i eksport są zwykłym używaniem. |
| [DSL Developers](licenses/Developers.md) | Niekomercyjne modyfikowanie i testowanie programu do własnego użytku oraz zgłaszanie PR. Własne niezależne wydania wymagają osobnej zgody. |
| [DSL CLA](licenses/CLA.md) | Osobna zgoda autora dotycząca wskazanego wkładu, w tym dalszego licencjonowania w DeltaUI i OEM. |
| [DSL OEM](licenses/OEM.md) | Niewiążące ramy ewentualnej współpracy z producentem, np. Dark Project. Dystrybucja, sprzedaż i komercyjna integracja aplikacji wymagają osobnej pisemnej umowy. |

Samo używanie aplikacji w pracy, także do tworzenia makr oszczędzających czas,
nie jest sprzedażą ani komercyjną integracją programu. Nie wolno natomiast
bez osobnej zgody sprzedawać aplikacji, odpłatnie jej udostępniać, rozpowszechniać
niezależnych wydań ani włączać jej do komercyjnych produktów lub usług.
Dozwolone przez Developers forki i udostępnianie kodu potrzebne do pracy nad PR
stanowią opisany tam wyjątek. Przed integracją wkładu wymagane jest wyraźne
zaakceptowanie odrębnego [DSL CLA 1.1](licenses/CLA.md) dla wskazanego wkładu;
współtwórca zachowuje prawa autorskie,
ale zezwala m.in. na wykorzystanie zaakceptowanego wkładu w umowach OEM.
Należy zachować treść i wersję akceptacji oraz identyfikatory objętych commitów.
Sam checkbox nie potwierdza praw autora do cudzych materiałów.
Własna legalnie zmodyfikowana kopia może służyć do zwykłej konfiguracji także
w pracy; płatny lub zlecony rozwój Programu wymaga osobnego uzgodnienia.

Community i Developers są obowiązującymi warunkami, a OEM pozostaje wzorem
do negocjacji. Nie oznacza zawartej współpracy ani poparcia producenta.
Wcześniej skutecznie udzielone prawa do starszych kopii i wkładu pozostają
zachowane. [Archiwum DSL 1.0](licenses/archive/1.0/LICENSE) dokumentuje poprzednie
warunki; nie stosuje się ich automatycznie do późniejszych zmian.
Komponenty osób trzecich zachowują własne licencje. Jest to projekt Source
Available, nie Open Source według OSI. Kontakt w sprawie dodatkowych uprawnień:
[konto gniewkooo](https://github.com/gniewkooo).

Projekt powstaje z pomocą narzędzi AI. Oznaczenia praw nie stanowią oświadczenia,
że każda linia została osobiście napisana przez właściciela projektu.
