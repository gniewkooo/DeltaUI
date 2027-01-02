# Wzory ESC i START

Renderer w `src/view/caps/artwork.rs` oblicza kształt i oświetlenie plastiku.
Pliki `escape.runs` i `start.runs` przechowują pomiary koloru oznaczeń
wraz z dwupikselowym marginesem wokół ich krawędzi. Wykorzystują lokalne
współrzędne nakładek. Program nie potrzebuje zdjęć źródłowych.

Kolejne odcinki zawierają trzy liczby `u16` w kolejności little-endian
(wiersz, pierwsza kolumna, liczba próbek), a następnie po trzy bajty RGB
na próbkę. Odcinki nie przecinają granicy wiersza. Oznaczenia czerwonego
ESC przepuszczają światło LED tylko w jasnej wstawce. START jest nieprzezroczysty.

| Nakładka | Siatka | Liczba próbek | Początek wycinka po obrocie EXIF |
| --- | --- | --- | --- |
| ESC | 560 × 560 | 47 713 | 1080, 1570 |
| START | 990 × 430 | 55 241 | 480, 1440 |

Aby zweryfikować próbkę z pozycji (x, y), dodaj do początku wycinka podane
niżej współrzędne zaokrąglone do najbliższego piksela. Przy dokładnej połowie
wybierz liczbę parzystą. Pomiar dotyczy zbliżeń `escape_szczegoly.JPG`
oraz `start_szczegoly.JPG` w orientacji pionowej 3024 × 4032.

- ESC — `(97 + 1.355x − 0.051y, 59 + 0.053x + 1.362y)`
- START — `(66 + 2.045x − 0.022y, 55 + 0.017x + 2.033y)`

Polecenie `cargo test --locked render_special_caps -- --ignored` zapisuje
pliki BMP w `%TEMP%\delta-frames`. Pliki `escape.bmp` i `start.bmp` pokazują
nakładki bez podświetlenia w skali pomiarowej, `sizes.bmp` pokazuje skalowanie,
a `white.bmp` pozwala ocenić białe podświetlenie na zwykłych klawiszach.
Porównanie próbek oznaczeń nie obejmuje modelowanych ścianek i odbić światła.
