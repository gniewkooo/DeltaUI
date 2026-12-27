# Dark Project ALU87B Delta

Uruchom `bin\DarkProjectDelta.exe` na Windows 10 lub 11 x64. Wystarczy sam EXE i zainstalowana przeglądarka Edge, Chrome lub Brave. Aplikacja otwiera lokalny interfejs w osobnym oknie przeglądarki. Pliki HTML, CSS i JavaScript są wbudowane w EXE. Program w Rust komunikuje się z klawiaturą przez systemowy interfejs HID. Serwer przyjmuje połączenia tylko na 127.0.0.1, sprawdza adres źródłowy strony i losowy identyfikator sesji. Po zamknięciu okna proces kończy pracę po około 150 sekundach bezczynności.

## Obsługa

1. Podłącz przez USB jedną klawiaturę Delta 87 ANSI i zamknij Web Lab. Program odczyta aktywny profil. Jeśli widzisz „Offline preview”, oglądasz dane przykładowe. Kliknij ikonę odświeżania obok Keyboard lub wybierz Home → Read.
2. Przed edycją możesz użyć Export, aby pobrać z klawiatury kopię .delta. Obejmuje ona 10 wspólnych makr. Import wymaga potwierdzenia, nadpisuje również te makra i może częściowo zmienić profil w razie przerwania komunikacji.
3. Wybierz profil. Zmiana pozycji na liście wczytuje dane. Home → Activate profile przełącza aktywny profil sprzętowy. Zapis wymaga aktywnego profilu.
4. W Assignment zaznacz klawisz na białej klawiaturze, wybierz typ przypisania i funkcję. Fn1 przełącza drugą warstwę. W Lighting wybierz Custom effect i Cust1–Cust5, kliknij klawisz i ustaw kolor. Przy braku zaznaczenia edytowany jest klawisz A.
5. W Macro okrągły przycisk rozpoczyna nagrywanie w oknie programu, a kwadrat zatrzymuje je po zwolnieniu klawiszy. Utrata fokusu anuluje bieżące nagranie. Znak wyboru wprowadza zdarzenie do listy, dyskietka zapisuje zmiany. Limit wynosi 80 zdarzeń i 32767 ms na opóźnienie. Akcje myszy można przypisać bezpośrednio w Assignment. Zapis zdarzeń myszy w makrach nie jest obsługiwany przez znany format.
6. W SNAP TAP wybierz grupę i dwa różne klawisze, priorytet oraz stan przełącznika. Limit wynosi 20 grup.
7. Save changes zapisuje wszystkie oczekujące zmiany profilu, również z innych zakładek. Program porównuje zmieniane sekcje z ostatnim odczytem i weryfikuje zapis przez USB. Jeśli odczyt wykaże konflikt, odczytaj profil ponownie.

## Kompilacja

Uruchom `build.cmd` z zainstalowanym Rust i Cargo dla Windows x64. Skrypt uruchamia testy i buduje wydanie offline. Na komputerze użytym do kompilacji potrafi też użyć przenośnego kompilatora z katalogu tymczasowego, dopóki pliki nie zostaną wyczyszczone. Gotowy EXE nie wymaga kompilatora ani .NET.

- `src/` zawiera serwer lokalny, komunikację USB, kodowanie zmian, kopie i testy.
- `ui/` zawiera interfejs. Otwarcie samego index.html uruchamia podgląd bez USB.
- `legacy/` zawiera zachowaną wersję C#.
- `cargo test --locked --offline` uruchamia testy na symulowanym urządzeniu.
- `cargo test connected_keyboard -- --ignored --nocapture` odczytuje rzeczywistą klawiaturę bez zapisu ustawień.
