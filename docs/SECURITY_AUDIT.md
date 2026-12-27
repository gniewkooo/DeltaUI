# Audyt bezpieczeństwa DeltaUI 1.0.1

Data: 27.12.2026. Repozytorium: gniewkooo/DeltaUI, gałąź security-hardening.
Punkt odniesienia main: 3ea312e3793b4d6c13291d82e0a719f40e0f97f7.
Sprawdzony commit kodu: aa636877f7824314309add690a67a7816c81a3ac.
Audyt statyczny oraz kompilacja i testy w GitHub Actions na Windows x64.
To nie jest certyfikat bezpieczeństwa ani wynik ponownego skanowania AV.

## Wynik i priorytety

| Priorytet | Ustalenie | Działanie |
| --- | --- | --- |
| Wysoki (łańcuch kompilacji) | Awaryjne uruchamianie Cargo z przewidywalnego katalogu TEMP; możliwość użycia podmienionego narzędzia. | Usunięto fallback; wymagane Cargo z zaufanego PATH. |
| Wysoki (pochodzenie instalatora) | Instalator mógł zapakować wcześniejszy plik bin/DeltaUI.exe. | Standardowy EXE jest przebudowywany z --locked i kopiowany przed pakowaniem; własny plugin ma osobny katalog. |
| Średni (USB) | Dopasowanie urządzenia w enumeracji nie weryfikowało ponownie VID/PID po otwarciu uchwytu. | HidD_GetAttributes i kontrola identyfikatorów przed raportami; zamknięcie niewłaściwego uchwytu. |
| Średni (UI) | Przedwczesny komunikat zakończenia operacji USB mógł zablokować wątek okna. | Nieblokujące try_recv; zachowanie oczekującej operacji. |
| Średni (CI) | Pływające wersje narzędzi/akcji oraz zapisujące się poświadczenia checkout. | Akcje przypięte do SHA, Rust i NSIS do wersji, persist-credentials wyłączone, ograniczono użycie tokena. |
| Średni (UI) | Niespójna wartość indeksu dostarczona przez urządzenie mogła trafić poza listę opcji. | Sprawdzanie pustej listy i ograniczenie indeksu. |
| Średni (instalator) | Instalacja /S pomijała interaktywną zgodę; awaria monitorowania przewijania mogła odblokować przycisk. | Odrzucenie /S; fail-closed w LicenseScroll. Dodano test CI. |
| Średni (FFI/GDI) | Nieudana lub nadmierna alokacja bufora GDI mogła skutkować błędnym wskaźnikiem lub rozmiarem wycinka. | Walidacja wymiarów i limitu 64 mln pikseli, kontrola uchwytów, sprzątanie i zachowanie poprzedniego bufora przy błędzie. |

Priorytety oznaczają względną wagę w tym audycie, nie potwierdzone CVE ani
udowodnione wykorzystanie przez napastnika. Nie modyfikowano protokołu RGB,
formatu profili, mapy klawiszy, wyglądu ani licencji. Nie dodano globalnego
przechwytywania wejścia, sieci, sterownika czy aktualizacji firmware.

## Przegląd zachowań

- **Wejście, makra:** main.rs obsługuje WM_KEYDOWN/UP, input.rs steruje jawnym
  trybem nagrywania. Utrata fokusu czyści stan przytrzymanych klawiszy
  i anuluje niedokończone nagranie. GetKeyState: Ctrl+S i Shift+Tab w input.rs,
  Caps Lock i Scroll Lock w view.rs. Nie znaleziono globalnych hooków,
  GetAsyncKeyState ani implementacji background keyloggera w aktywnym kodzie.
  Limit 80 zdarzeń i 32767 ms na zdarzenie. Makra mogą zawierać dane wpisane
  świadomie w trybie nagrywania, więc należy chronić eksporty.
- **HID:** systemowe wywołania HID/SetupAPI/Configuration Manager, jawna
  definicja urządzenia i kryteria interfejsu; standard VID 342D, PID E40F.
  Raporty feature o stałej długości 256, identyfikator raportu 7.
  Odczyt stanu przed zapisem, porównanie zmienionych sekcji i odczyt zwrotny.
  W razie rozłączenia możliwy częściowy zapis; to nie transakcja atomowa.
  Weryfikacja VID/PID nie jest kryptograficznym uwierzytelnieniem urządzenia.
- **Pliki:** profil ma kontrolowany format i dokładny rozmiar (5286 bajtów);
  import sprawdza poprawność danych, a SHA-256 z BCrypt wykrywa niespójność,
  lecz nie uwierzytelnia autora. Ustawienia mają nagłówek i trzy ograniczone
  wartości. Odczyt jest ograniczony rozmiarem; zapis używa osobnego pliku
  tymczasowego z create_new i rename. Nie traktować tego jako sandbox
  chroniącego przed lokalnymi reparse points, podmianą ścieżki czy napastnikiem
  z dostępem do tego samego konta. Nie stwierdzono potrzeby zmiany formatu.
- **Rejestr:** język HKCU Software\DeltaUI, odczyt języka instalatora i wpisy
  odinstalowania HKCU. Instalator rejestruje nazwę, ścieżkę, wersję, deinstalator
  i skróty. Nie znaleziono rejestracji autostartu, usług ani modyfikacji HKLM
  w aktywnej aplikacji i projekcie NSIS.
- **Instalator:** RequestExecutionLevel user, stała ścieżka LocalAppData
  Programs\DeltaUI, potwierdzenie licencji, istniejące opcje naprawy,
  reinstalacji i usunięcia. Usuwa nazwane pliki oraz, wyłącznie po rezygnacji
  z zachowania kopii, pliki *.delta w katalogu programu; nie usuwa
  rekurencyjnie całych katalogów użytkownika. README otwierany na życzenie
  przez ExecShell, fallback systemowy notepad.exe z cudzysłowami.
  Nadpisanie/odinstalowanie nie jest pełną transakcją i test wznowienia
  po awarii nadal jest potrzebny. Reparse points i niestandardowe DLL w
  katalogu programu wymagają odrębnej dynamicznej weryfikacji.
- **PE/DLL:** statyczny dumpbin /DEPENDENTS wygenerowanego EXE pokazał HID.DLL,
  CFGMGR32.dll, ADVAPI32.dll, bcrypt.dll, COMDLG32.dll, KERNEL32.dll,
  USER32.dll, dwmapi.dll, GDI32.dll, bcryptprimitives.dll, ntdll.dll,
  VCRUNTIME140.dll oraz systemowe API sets. Plugin importuje USER32 i KERNEL32;
  instalator ADVAPI32, SHELL32, ole32, COMCTL32, USER32, GDI32, KERNEL32.
  Brak jawnego LoadLibrary w aktywnym kodzie Rust nie dowodzi braku
  dynamicznego ładowania przez biblioteki lub instalator. Dumpbin nie bada
  kolejności wyszukiwania DLL w czasie uruchomienia. Nie wykonywano
  testu z podstawianiem bibliotek, Procmon ani sandboxa malware.
- **Unsafe/FFI:** przejrzano granice Win32, HID, GDI, BCrypt, uchwyty i
  buforowanie. Zabezpieczono nieudane alokacje GDI; kod nadal wymaga
  unsafe z uwagi na natywne API. Nie wykonano formalnej weryfikacji
  bezpieczeństwa pamięci, fuzzingu ani sanitizers.
- **Sieć/procesy:** w przejrzanych aktywnych źródłach nie znaleziono klienta
  sieci, telemetry, iniekcji procesów lub mechanizmu pobierania payloadów.
  Build może pobierać zależności, instalator może otwierać lokalne README.
  Nie jest to dowód dynamicznego braku sieci w dowolnym pliku EXE.
- **Zależności:** Cargo.lock obejmuje winres 0.1.12, proc-macro2 1.0.107,
  quote 1.0.47, serde / serde_core / serde_derive 1.0.230, syn 3.0.10,
  toml 0.5.11, unicode-ident 1.0.27. Wszystkie są zależnościami kompilacji
  (winres i przechodnie), nie dodatkowym runtime aplikacji. Lockfile
  zawiera sumy kontrolne. Nie aktualizowano ich na ślepo. W sprawdzeniu
  ścieżek katalogów crates/<nazwa> w repozytorium RustSec nie znaleziono
  odpowiadających katalogów (404); to ograniczony przegląd, nie pełne
  cargo audit/deny ani potwierdzenie braku podatności, w tym w standardowej
  bibliotece Rust, MSVC, SDK, NSIS czy pakietach CI. Cargo audit i cargo deny
  nie były dostępne lokalnie; nie instalowano dodatkowych narzędzi na
  komputerze użytkownika. Licencje pozostawiono bez zmian; kompletność
  informacji o komponentach zewnętrznych wymaga sprawdzenia przed wydaniem.

## VirusTotal i CAPA — analiza zgłoszonych wyników

Stare raporty użytkownika dotyczą innych binariów. Aplikacja: 3/70
(Bkav W32.Malware.125DADFB, CrowdStrike Win/malicious_confidence_70% (D),
SecureAge Malicious). Instalator: 4/70 (Arctic Wolf Unsafe, Kaspersky
VHO:Trojan.Win32.Dllhijack.gen, SecureAge Malicious, Symantec
ML.Attribute.HighConfidence). Nie pobierano ani nie przesyłano binariów
do VT. Nie przypisujemy etykiet konkretnym funkcjom bez dowodów z analizy
oryginalnego PE. Nie stwierdzono niezależnie, że są to false positives.

| Zgłoszona reguła | Możliwe objaśnienie i granica dowodu |
| --- | --- |
| T1056 / T1056.001 | Obsługa zdarzeń własnego okna i makr, GetKeyState. To nie jest dowód globalnego keyloggera. |
| T1027 | Kompresja instalatora NSIS, optymalizacja i strip kodu mogą zmieniać statyczny obraz PE; nie potwierdzono konkretnej reguły. |
| T1129 | Importy Win32, ładowanie modułów przez system/NSIS. Statyczny import nie dowodzi DLL hijackingu. |
| T1012 | Odczyt/zapis ustawień i rejestracji aplikacji w HKCU. |
| T1057, T1082, T1083 | Nie ustalono dokładnych adresów lub funkcji w starym PE; enumeracja urządzeń, informacji systemowych i operacje na plikach mogą dawać ogólne sygnały, ale nie są dowodem pochodzenia tych reguł. |
| BCrypt | SHA-256 do kontroli integralności kopii profilu jest potwierdzony w protocol.rs. |
| XOR, Base64, RC4 PRGA, QPC, PE parsing/sections/exports | Nie potwierdzono, że zgłoszone sekwencje odpowiadają logice aplikacji. QPC może wynikać z pomiaru czasu; kompilator, runtime i NSIS mogą zawierać ogólne procedury. Potrzebny raport z offsetami i właściwe binaria. |

Brak sieci, dropped files, IDS/Sigma w relacji użytkownika nie jest
samodzielnie zweryfikowanym wynikiem z sandboxa. Celem zmian jest
usunięcie rzeczywistych ryzyk i zwiększenie weryfikowalności,
nie zmiana kodu wyłącznie w celu ominięcia detekcji AV.

## Weryfikacja zautomatyzowana

Run: https://github.com/gniewkooo/DeltaUI/actions/runs/52183734207
(27.12.2026, commit aa636877f7824314309add690a67a7816c81a3ac).

| Sprawdzenie | Wynik |
| --- | --- |
| cargo fmt --all -- --check | NIEZALICZONE, kod 1 w obu konfiguracjach; istniejące różnice formatowania, CI jawnie raportuje jako nieblokujące. Nie wykonano masowego formatowania niezwiązanych plików. |
| cargo check --locked | OK, obie konfiguracje |
| cargo clippy --locked --all-targets | OK, obie konfiguracje (bez wymuszania -D warnings) |
| cargo test --locked | OK: standard 36 passed, 0 failed, 6 ignored; custom-keyboard 36 passed, 0 failed, 4 ignored |
| cargo build --locked --release | OK, obie konfiguracje |
| build-installer.cmd + NSIS /WX | OK, standard, NSIS 3.13.0 |
| Instalacja /S | OK: proces zwraca błąd, katalog instalacji nie powstaje na czystym runnerze |
| dumpbin /DEPENDENTS | OK, aplikacja, plugin i instalator |
| SHA-256 | OK, zapis w logu |
| Interaktywny install/repair/upgrade/uninstall, rzeczywisty HID | NIE WYKONANO, brak podłączonego Windows i fizycznego sprzętu do testów |
| Authenticode i ponowny skan AV | NIE WYKONANO, brak autoryzowanego certyfikatu i zgody na przekazanie plików |
| cargo audit, cargo deny | NIE WYKONANO pełnego skanu, brak lokalnych narzędzi |

Nie uruchamiano testów oznaczonych ignored, zwłaszcza zapisujących na
fizyczną klawiaturę. Testy domyślne korzystają z transportu w pamięci i
obejmują natywne okno UI. Nowe testy: dopasowanie VID/PID, przedwczesne
powiadomienie USB, ograniczenie indeksu popup, nieprawidłowe rozmiary GDI.
Wszystkie osiem commitów zmian kodu miało zielone końcowe CI; wyjątek
formatowania jest opisany jawnie. Zielone CI nie zastępuje testu na
Windows 10/11 użytkownika.

### Hashe kompilacji testowej, nie plików opublikowanego wydania

```text
5ed314b9280bd762dc6191f73ec0c2301307d04e250f55f0d2042a4f81d54eff  DeltaUI.exe
30050f62486d35aa416a212720d0390a5bf91ad9e45a3da379e308d5b3bbbb0f  DeltaUI-Setup.exe
```

Źródło: log standardowego joba 161367028826,
Rust 1.101.0 x86_64-pc-windows-msvc, NSIS 3.13.0.
Binariów nie opublikowano, nie dołączono jako publicznych artefaktów CI
ani nie skopiowano na komputer użytkownika. Hashe identyfikują wyłącznie
wygenerowane w tym runie pliki bez podpisu, nie przyszłą kompilację
lub pliki zmienione przez podpis. Przed dystrybucją wygenerować manifest
ponownie dla konkretnych wydawanych plików.

## Commity (kolejność)

1. 76fdc68ec0a6968264115c97cac5284e794c6b80 — Build installer from fresh trusted toolchain output
2. 4c394ccc86b3253896065457bd103863caaf1943 — Verify opened HID device identity before feature reports
3. eadb972ac6a4acf07c7deb34cb3d6bbccfce8162 — Keep UI responsive during premature USB completion notifications
4. 5eb9e18cff4a02bcfd39ce71402edf3a23855d42 — Pin CI toolchain and actions; record test-build hashes
5. 12f10c294f1b8686c638a34635de88fd920b807a — Bound menu indices from device-provided values
6. 90f01f2755ddc0804ee0eda45f0804ad30c01fae — Require interactive license acceptance during setup
7. c42300435d0694c14b98510025889fecb0df16df — Test license consent and inspect packaged PE imports
8. aa636877f7824314309add690a67a7816c81a3ac — Handle oversized and failed GDI back-buffer allocations safely

Dokumentacja niniejszego raportu jest odrębnym commitem. Nie zawiera
samoodnoszącego identyfikatora SHA; jego identyfikator jest widoczny
w historii gałęzi. Nie merge'owano main ani nie zmieniano widoczności repo.

## Zakres plików

Poniższe pliki źródłowe/config/licencyjne pobrano z tego samego snapshotu
do przeglądu. Analiza bezpieczeństwa koncentrowała się na aktywnych ścieżkach
kompilacji i kodzie wykonywalnym, nie na szczegółowym audycie prawnym
każdego tłumaczenia. Katalog legacy (C# oraz web) zinwentaryzowano po
drzewie repozytorium, ale nie przeprowadzono audytu całej jego zawartości;
pozostaje poza kompilacją natywnego EXE i instalatora.

```text
.github/pull_request_template.md
.github/workflows/ci.yml
.github/workflows/release.yml
.gitignore
Cargo.lock
Cargo.toml
LICENSE
README.md
build-installer.cmd
build.cmd
build.rs
docs/ADDING_KEYBOARDS.md
examples/custom_keyboard.rs
installer/DeltaUI-Setup.nsi
installer/LicenseScroll.c
installer/licenses/LICENSE.de.txt
installer/licenses/LICENSE.es.txt
installer/licenses/LICENSE.fr.txt
installer/licenses/LICENSE.pl.txt
installer/licenses/LICENSE.ru.txt
installer/licenses/LicensePage.en.txt
licenses/CLA.md
licenses/Community.md
licenses/Developers.md
licenses/OEM.md
licenses/archive/1.0/Community.md
licenses/archive/1.0/Developers.md
licenses/archive/1.0/LICENSE
licenses/archive/README.md
src/draw.rs
src/editor.rs
src/hid.rs
src/i18n.rs
src/input.rs
src/keyboards/delta_layout.rs
src/keyboards/mod.rs
src/lighting.rs
src/main.rs
src/matrix.rs
src/model.rs
src/protocol.rs
src/settings.rs
src/tests.rs
src/translations.txt
src/view.rs
src/win.rs
```

## Decyzja o wydaniu

**Nie uznawać tej kompilacji jeszcze za gotową do publicznego wydania.**
Najpierw rzeczywisty test na czystym Windows (w tym VCRUNTIME140.dll),
interaktywna instalacja/naprawa/reinstalacja/upgrade/deinstalacja,
zachowanie profili i makr, test RGB i odczytu klawiatury, kontrola zależności
i finalnych artefaktów. Dodatkowe testy zapisujące do sprzętu jedynie
za odrębną zgodą i z wcześniej sprawdzoną kopią. Nie wyłączać ochrony AV.
Zalecane podpisywanie Authenticode według BUILD_SECURITY.md, lecz podpis
ani nowy wynik skanowania nie zastępują audytu. Publikacja i merge tylko
na odrębne polecenie właściciela.
