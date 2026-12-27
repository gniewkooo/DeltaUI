# Jak dodać własną klawiaturę

Projekt pozwala zbudować osobny wariant aplikacji z własną definicją urządzenia.
Domyślna kompilacja zawsze używa Delty. Nie ma automatycznego wykrywania innych
modeli, systemu wtyczek ani ładowania kodu z plików podczas działania aplikacji.
Zmiany w Rust wymagają ponownej kompilacji.

## 1. Ustal zgodność urządzenia

Obecna implementacja obsługuje protokół Delty: raporty HID Feature po 256 bajtów,
Report ID 7, 96 pozycji matrycy, 3 profile, 2 warstwy przypisań, 5 palet RGB,
10 wspólnych makr i 20 grup Key Priority. To ograniczenia obecnego kodu, a nie
obietnica możliwości innej klawiatury.

VID/PID i nazwę produktu można ustalić na podstawie informacji o urządzeniu USB.
Musisz również znać właściwą kolekcję HID, jej Usage/Usage Page i format poleceń.
Sama zmiana VID/PID nie zapewnia zgodności protokołu. Nie kieruj poleceń Delty do
niezweryfikowanego urządzenia. Pracuj na własnym sprzęcie i zrób kopię ustawień.

## 2. Uruchom działający szablon

Plik `examples/custom_keyboard.rs` jest modułem aplikacji, nie osobnym programem.
Początkowo korzysta z dokładnie tej samej definicji co Delta, aby dało się sprawdzić
ścieżkę rozszerzenia bez zmiany zachowania.

```powershell
cargo test --locked --features custom-keyboard
cargo build --locked --release --features custom-keyboard
```

Albo uruchom `build.cmd --features custom-keyboard`. Wynikiem jest
`bin/DeltaUI.exe`. Bez tej opcji `build.cmd` buduje zwykłą Deltę.
Nie uruchamiaj `cargo run --example custom_keyboard`; to nie jest cel Cargo.

## 3. Zdefiniuj tożsamość USB

W `examples/custom_keyboard.rs` zastąp stałą `DEVICE` własną definicją.
Poniższe wartości są identyfikatorami oryginalnej Delty, nie przykładowego nowego modelu:

```rust
pub const DEVICE: crate::keyboards::Device = crate::keyboards::Device {
    vendor_id: 0x342d,
    product_id: 0xe40f,
    product_prefix: "DPKB_DELTA_87",
    product_suffix: "ANSI",
    usage: 1,
    usage_page: 0xff01,
    not_found: "Connect your supported keyboard via USB and retry.",
    multiple_found: "Connect only one supported keyboard.",
};
```

Filtr sprawdza VID/PID w ścieżce HID, początek i koniec nazwy produktu bez
rozróżniania wielkości liter, Usage, Usage Page oraz długość raportu Feature.
Nie usuwaj tych sprawdzeń, aby program nie otwierał przypadkowej kolekcji HID.
Wiele pasujących urządzeń blokuje połączenie.

## 4. Dodaj mapę klawiszy

Skopiuj `src/keyboards/delta_layout.rs` do `src/keyboards/my_layout.rs` i dodaj
`pub mod my_layout;` w `src/keyboards/mod.rs`. Następnie w szablonie zmień eksport:

```rust
pub use crate::keyboards::my_layout::{CODES, KEYS, LABELS};
```

Znaczenie danych:

| Element | Znaczenie |
| --- | --- |
| `CODES: [u8; 96]` | Kod użycia HID dla każdej pozycji matrycy; 0 oznacza brak zwykłego kodu |
| `LABELS: [&str; 96]` | Nazwa pozycji używana przez edytor |
| `KEYS: [Key; N]` | Widoczne klawisze; `N` może być inne niż 87 |
| `Key.id` | Indeks w matrycy i danych profilu, **nie** kod HID ani numer klawisza na ekranie |
| `Key.x`, `Key.y`, `Key.w` | Położenie i szerokość w jednostkach klawisza |

Typ `Key` możesz zaimportować przez `use super::delta_layout::Key;` albo skopiować
jego definicję. Każdy widoczny klawisz musi mieć unikatowe `id` w zakresie 0–95,
niepustą etykietę i dodatnią szerokość. Nie przestawiaj indeksów matrycy na podstawie
samej kolejności klawiszy na obudowie — muszą odpowiadać formatowi urządzenia.

## 5. Sprawdź założenia poza definicją urządzenia

Wydzielenie mapy jest punktem wejścia do portowania, nie uniwersalnym sterownikiem.
Przy większych różnicach trzeba zmienić również:

| Pliki | Co sprawdzić |
| --- | --- |
| `src/protocol.rs` | Polecenia, Report ID, rozmiary sekcji, profile, odczyt i weryfikacja zapisu, format `.delta` |
| `src/editor.rs` | Walidacja indeksów, akcji i limitów; specjalna pozycja Fn = 71 |
| `src/model.rs` | Dane podglądu, rozmiary buforów i domyślne przypisania, w tym Fn = 71 |
| `src/input.rs` | Fn = 71, przywracanie przypisań i nagrywanie makr |
| `src/view.rs` | Wymiary obudowy 19.44 × 7.48, etykiety nadruków i ikony zależne od indeksu, nazwy modelu |
| `src/main.rs` | Tytuł okna |
| `src/hid.rs` | Transport Windows HID, jeżeli urządzenie używa innego rodzaju raportów |

Inny protokół wymaga napisania jego obsługi i dostosowania modelu aplikacji.
Trait `Transport` w `protocol.rs` oddziela wysyłanie/odbieranie raportów od logiki
poleceń; testy w `src/tests.rs` pokazują transport w pamięci, bez sprzętu.
Nie oznaczaj kopii innego formatu nagłówkiem Delty i nie importuj kopii Delty do
niezgodnego urządzenia.

## 6. Zweryfikuj port

1. Uruchom testy domyślne oraz z `--features custom-keyboard`.
2. Dopisz testy protokołu z transportem w pamięci dla własnych poleceń, błędnych
   odpowiedzi, nieaktywnego profilu, równoległych zmian i niepotwierdzonego zapisu.
3. Sprawdź układ i hitboxy: `cargo test --locked --features custom-keyboard native_render -- --ignored --nocapture`.
4. Dopiero po potwierdzeniu protokołu sprawdź odczyt na swoim urządzeniu.
   `connected_keyboard` otwiera aktualnie wybrany model i czyta jego aktywny profil.
   Test nie zapisuje ustawień, ale wysyła żądania HID odczytu.
5. Zrób eksport, sprawdź pojedynczą zmianę, odczytaj wynik ponownie i sprawdź
   import kopii. Domyślne testy nie dowodzą zgodności nowego sprzętu.

W pull requeście podaj model, wariant układu, identyfikatory USB, sprawdzone funkcje
i sposób weryfikacji. Nie dodawaj prywatnych kopii profili, makr ani surowych
przechwyceń z urządzenia. Kod w `legacy/` jest archiwalny i nie korzysta z nowej
definicji — zmiany należy robić w aktualnej aplikacji Rust.
