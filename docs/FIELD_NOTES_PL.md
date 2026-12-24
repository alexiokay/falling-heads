# Falling Heads · Field Notes

[Zobacz 14 ujęć z gry](field-notes/index.html) · [Karta i planer](field-notes/karta.html) · [Moce widzów](field-notes/karta.html#moce) · [Sterowanie i kod źródłowy](../README.md)

**Karta wyprawy** działa w przeglądarce bez internetu. Wpisz swoje poziomy i wybierz cele. Zobaczysz łączny koszt oraz zmianę zasięgu, siły i czasu odnowienia. Na drugiej stronie wyszukasz wszystkie 34 moce. Kliknięcie kodu kopiuje go do schowka. Kartę i wybrane polecenia można wydrukować oddzielnie. Planer nie odczytuje ani nie modyfikuje zapisów gry.

## Pierwsze pięć minut

1. Na pulpicie wybierz **Falling Heads - Field Notes**. Zobaczysz ilustrowane doliny i bohaterów w stylu pikselowym. Miętowe narożniki trzymają się twojej głowy nawet w tłumie. Bohater odbija się sam.
2. Przesuwaj go w locie nad wybrany blok. Naciśnij **Shift** tuż przed uderzeniem. Dolny pasek pokazuje, ile czasu pozostało do następnego pikowania. Wzmocnione uderzenie dotyczy pierwszego trafionego podłoża.
3. Sprawdź cel po prawej. Na początek rozbijasz 16 bloków. Za ukończenie dostaniesz pieczęć, owoc i 60 XP. Zadania rosną wraz z postępem. Zmiana niedokończonego zadania zeruje **tylko jego licznik**.
4. Wciśnij **B**. Pierwsze ulepszenie każdego rodzaju kosztuje jedną pieczęć. Lodestone pomaga, jeśli często mijasz rudę. Do biegów polecam Coil boots. Kolejne poziomy wymagają też minerałów.
5. Otwórz **J**. Za każdą nowo odkrytą krainę dostajesz pieczęć. Z biegiem czasu zbierzesz osiem stempli. Wybierz inny odwiedzony region. Podróż kosztuje dwa kawałki węgla dopiero po znalezieniu wolnego lądowiska. Zwykłe portale i atlas mają wspólny czas odnowienia.

## Klawiatura i mysz

| Klawisz | Działanie |
| --- | --- |
| A / D lub ← / → | Steruj odbiciem. W wodzie W / S zmienia wysokość, spacja pozwala wypłynąć. |
| Shift | Pikuj. Czas odnowienia zaczyna się od 5 s. |
| C | Zmień styl odbicia podczas gry. |
| E | Użyj pobliskiego portalu. |
| B | Otwórz warsztat. |
| J | Przeglądaj atlas lub wybierz powrót. |
| K | Zaproś towarzysza lub odeślij go do obozu. |
| L | Wybierz bieg z lampionami. |
| H | Otwórz trzy strony mocy widzów. Kliknięcie uruchamia moc przez tę samą kolejkę co polecenia z czatu. |
| F2 | Schowaj lub przywróć pełny pasek ekwipunku. |
| F5 | Zapisz postęp wyprawy. |
| Esc | Zatrzymaj grę, zajrzyj do ustawień lub wznów rozgrywkę. |

Przyciski na dolnym pasku mają te same funkcje co odpowiadające im klawisze. W **Guide** można ukryć znacznik, wybrać klasyczne tło, złagodzić efekty i zdecydować, kiedy zużywać owoce.

Moc **!MAGNET** przyciąga minerały przez 8 sekund. Miętowy krąg ze złotymi strzałkami wyznacza granicę przyciągania. Ponowna aktywacja odświeża czas działania. Gdy kilka mocy równocześnie rozbije jeden blok, jego zawartość i punkty dostajesz jeden raz.

## Warsztat i drużyna

Każdy z trzech elementów wyposażenia ma trzy poziomy. **Impact bit** dodaje po jednym punkcie obrażeń przy pikowaniu. **Lodestone** zwiększa zasięg zbierania rudy o jedno pole na poziom. **Coil boots** skracają czas odnowienia o 0,6 s na poziom. Zmiany działają od razu.

Rozbijaj także drzewa. **Trail basket** zamienia jedno drewno i dwa włókna w cztery owoce. **Feed crew** wydaje zapasy na leczenie rannych mieszkańców w promieniu ośmiu pól. Wybierz **Keep fruit**, jeśli chcesz oszczędzać owoce. **Sun fruit** leczy pobliską drużynę do pełna za jeden owoc i trzy sztuki złota. Jeżeli nikt w pobliżu nie potrzebuje pomocy, składniki zostają w plecaku.

### Towarzysze

Możesz odblokować całą czwórkę. W danej chwili działa premia jednego przyjaciela. Przełączanie odblokowanych towarzyszy jest bezpłatne.

| Przyjaciel | Koszt zaproszenia | Premia |
| --- | --- | --- |
| Pip, zięba | 2 czerwone kamienie | 10 dodatkowych XP za pokonanego przeciwnika |
| Clover, pszczoła | 1 szmaragd | 1 owoc za każde 6 zebranych rud |
| Glint, ćma | 1 diament | Udane pikowanie skraca pozostały czas odnowienia o sekundę |
| Dusk, nietoperz | 1 netheryt | 1 złoto za każde 4 udane pikowania |

Przyjaciel leci obok bohatera. W trybie znakowym oraz przy śledzeniu promieni zachowujesz premie, a towarzysz jest ukryty. Łagodne efekty wyłączają kołysanie i mimikę.

### Biegi z lampionami

Naciskaj A lub D zgodnie ze wskazówką w prawym górnym rogu. Złoty lampion zaliczysz, przecinając go. Przy niebieskim musisz być w trakcie pikowania. **Meadow** wymaga 6 lampionów w 60 sekund i daje 90 XP oraz jedną pieczęć. **Tempest** wymaga 10 w 45 sekund i daje 180 XP i dwie pieczęcie. Pauza zatrzymuje zegar. Przerwanego biegu nie zalicza się do rekordów. Zwykłe zadania pozostają aktywne.

## Profile, zapis i powrót do poprzedniego wydania

**Falling Heads - Play** uruchamia tę samą wersję z dotychczasową grafiką i wybranym pakietem. **Field Notes** używa osobnych ustawień obrazu i motywu. Oba skróty współdzielą postać oraz postęp. Włączenie ASCII, śledzenia promieni lub innej paczki może zmienić wygląd albo przywrócić klasyczne tło.

Gra przechowuje zasoby, XP, ulepszenia, zadania, atlas, wyniki, towarzyszy i ustawienia wyprawy w `%APPDATA%\FallingHeads\expedition.json`. Poprzedni sprawny zapis ma rozszerzenie `.bak`. Teren oraz chwilowy stan rozgrywki powstają na nowo przy uruchomieniu. Gra sprawdza zmiany co 12 sekund, przy pauzie i przy normalnym wyjściu. Przy otwartym drugim egzemplarzu jeden proces może zapisywać dany profil. Komunikat o wyłączonym zapisie w galerii dotyczy testu. Jeśli pojawi się podczas zwykłej gry, zamknij drugi egzemplarz i sprawdź komunikat w menu. Przed przenosinami skopiuj cały folder przy zamkniętej grze.

Każda lokalna publikacja otrzymuje osobny folder w `builds` i plik `active.json`. W folderze jest też wskaźnik `active-before-<wersja>.json` z poprzednim wydaniem. Jeśli chcesz sprawdzić starszą wersję, zamknij grę, wykonaj kopię zapisów i obecnego wskaźnika. Przywróć poprzedni wskaźnik pod nazwą `active.json` i sprawdź `Launch-FallingHeads.ps1 -ResolveOnly`. W starszych wydaniach użyj skrótu **Play**.

## Dla twórcy

W katalogu gry na tym komputerze jest zestaw Rust 1.99.1, lokalne poprawki Bevy i narzędzia NVIDIA. Wersja do kontroli interfejsu zawiera dodatkowe narzędzia testowe. Sprawdzenie ścieżek obu skrótów nie uruchamia okna gry.

```powershell
$env:RUSTUP_TOOLCHAIN = '1.99.1'
cargo test --locked --offline -j 1
.\tools\Check-FallingHeadsArchitecture.ps1 -SkipTests
cargo rustc --locked --offline -j 1 --bin falling-heads -- -C opt-level=3
.\tools\Test-FieldBook.ps1 -SkipBuild -Executable target/debug/falling-heads.exe
.\tools\Launch-FallingHeads.ps1 -ResolveOnly
.\tools\Launch-FallingHeads.ps1 -FieldNotes -ResolveOnly
```

`Test-FieldBook.ps1` uruchamia grę jeden raz w tle, zapisuje 28 ujęć do `target/expedition/shots` i sprawdza świeżość oraz zawartość obrazów. Korzysta z profilu testowego.

### Gdy komputer zwalnia

Otwórz [Check-PC-load.cmd](../tools/Check-PC-load.cmd) w Eksploratorze. Wykona jeden pomiar i poczeka na klawisz. Nie wymaga administratora, nie zapisuje raportu na dysku i nie wyłącza aplikacji. Jeśli Windows udostępnia liczniki, zobaczysz użycie pliku stronicowania, najbardziej zajęty dysk i obciążenie karty NVIDIA wraz z zajętą pamięcią obrazu. Te wartości dotyczą całego komputera. „Blender via Codex (all)” oznacza wszystkie widoczne procesy Blendera uruchomione przez Codex, w tym z innych rozmów. Pojedynczy odczyt może ominąć krótki skok, dlatego warto uruchomić narzędzie podczas spowolnienia.

W czasie kompilacji sprawdź **Commit used** oraz liczbę GiB, które pozostały do limitu. [Microsoft opisuje mechanizm pamięci zadeklarowanej](https://learn.microsoft.com/en-us/troubleshoot/windows-client/performance/introduction-to-the-page-file). Ten limit może się wyczerpać przy wciąż dostępnej pamięci RAM.

**CPU** podaje procent mocy całego procesora. **PrivateGiB** to pamięć prywatna, której część może być poza RAM. Narzędzie rozpoznaje nazwy procesów gry i wybrane ścieżki serwerów. Grupy „all” obejmują też inne projekty. Procesy chronione oraz bardzo krótkie skoki obciążenia mogą umknąć. Wynik pokazuje chwilowe użycie zasobów. Do porównania warto powtórzyć pomiar w czasie przycięcia i po nim.

### Wydanie dla gracza

Poniższy skrypt kompiluje grę w profilu `release` bez dodatkowych sond i przygotowuje biblioteki obok programu. Domyślne ustawienia dla tej maszyny to `-Jobs 1`, optymalizacja na poziomie 3, 32 części kompilacji, ograniczone symbole i wyłączone LTO między bibliotekami. Przełącznik `-ThinLto` przywraca ustawienia profilu z pliku Cargo. Wymaga więcej pamięci. Drugie polecenie wykonuje jedną próbę gry w tle, w osobnym katalogu. Sprawdza lądowanie w ośmiu biomach, przejście przez portal i trzynaście obrazów z gry. Wyniki znajdziesz w `target/expedition/player-check-...`.

```powershell
.\tools\Build-FallingHeadsPlayer.ps1 -Jobs 1
.\tools\Test-FallingHeadsPlayer.ps1
```

Po ocenie wersji przygotuj lokalne wydanie poleceniem `.\tools\Publish-FallingHeads.ps1 -Executable target/release/falling-heads.exe`. Polecenie przełącza oba skróty. Kopiuje także lokalnie zainstalowane pakiety. Przed dystrybucją poza ten komputer oddziel zasoby prywatne oraz zweryfikuj licencje.

Weryfikacja bez uruchamiania gry to `.\tools\Test-FallingHeadsInstall.ps1`. Obejmuje oba skróty, program, biblioteki i spis plików `assets.sha256.json`. Opcja `-CompareSource` dodatkowo porównuje z aktualnym katalogiem projektu. Użyj jej również do pierwszego wydania Field Notes, które nie miało jeszcze spisu. Zmiany w źródłach po publikacji mogą wtedy dać uzasadnioną różnicę. Skrypt `FallingHeadsAssets.ps1` kopiuje grafikę, dźwięk, konfigurację i licencje. Pomija dane Git, metadane systemu, materiały pomocnicze, skrypty konwersji i nieużywane nagrania MP3 z darmowej paczki. Oryginały pozostają w źródłach.

Jeżeli LLVM wyczerpie limit pamięci przy budowie głównego programu, użyj `.\tools\Build-FallingHeadsPlayer.ps1 -LowMemory`. Dla samej gry ten wariant stosuje 128 części i wyłącza dane diagnostyczne. Zachowuje poziom optymalizacji 3 oraz pamięć podręczną bibliotek. Wykonaj ten sam test gracza. Przy publikacji takiej wersji dodaj `-OmitSymbols`, aby nie przenieść starszego pliku PDB. Gdy potrzebne będą pełniejsze ślady błędów, skompiluj i przetestuj zwykły wariant z symbolami.

Skrypt przygotowujący biblioteki NVIDIA sprawdza sumę pobranego archiwum i czterech potrzebnych plików. Zachowuje poprawne nagłówki, dzięki czemu kolejna kompilacja nie przebudowuje z tego powodu bibliotek graficznych ani fizyki. `.\tools\Test-FallingHeadsSdk.ps1` sprawdza pierwszą instalację, powtórzenie i odtworzenie pojedynczych plików w osobnym katalogu. Wymaga pobranego wcześniej archiwum.

### Źródła i grafika

- Kod wyprawy, premii i zapisu jest w `src/systems/progression/expedition`. Menu jest w `src/systems/pause_menu_system` i `src/systems/ui`.
- `tools/field-notes` zawiera źródła grafiki bohaterów, stworzeń i terenu. Przy zmianach wykonaj tam `npm ci`, `npm run draw` i `npm test`. Wspólny warsztat rysowania panoram i ikon korzysta z `tools/pixel-paper.mjs` oraz skryptów `draw-almanac.mjs`, `draw-valleys.mjs`, `draw-lanterns.mjs`, `draw-friends.mjs` i `draw-magnet.mjs`. Dźwięki tworzy `tools/sound-almanac.mjs` z pomocą FFmpeg.
- Testy grafiki obejmują również przezroczystość pola magnesu i pisownię stałych ścieżek do plików używanych w kodzie Rust. Działają bez uruchamiania gry.
- Sceneria składa się z warstw o różnym przesunięciu względem kamery. Klasyczne tło łączy kafelki w panele. Wynik FPS na pojedynczym ujęciu zależy od maszyny i momentu przechwytywania. Porównuj te same ustawienia i obszary po załadowaniu shaderów.
