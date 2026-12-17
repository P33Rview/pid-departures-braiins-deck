# PID Departures 0.1.6 – Braiins Deck

Prototyp domácí odjezdové tabule PID v Rustu, kompilovaný do WebAssembly.
Rozlišení první verze: celá obrazovka Decku 1280 × 480, pět nejbližších odjezdů.

## Změny verze 0.1.6

- Nejvýše pět nejbližších vyhovujících odjezdů v živém i demo režimu.
- Vyšší řádky (64 px namísto přibližně 53 px) a větší písmo.
- Síťový limit, interval aktualizací, filtrování i konfigurace zůstávají bez změny.

## Změny verze 0.1.5

- Odstraněno tlačítko ZKUSIT DEMO / ŽIVÁ DATA a jeho dotyková obsluha.
- Nadpis využívá uvolněnou šířku, hodiny zůstávají vpravo. Žádné změny dotazů, filtrů ani odjezdů.
- Demo zůstává volitelné pouze v administraci widgetu; výchozí režim jsou živá data.

## Změny verze 0.1.4

- Všech šest textových parametrů deklarováno podle SDK jako `optional: true`, bez výchozí hodnoty. Webový formulář tedy dovoluje uložit opravdu prázdné pole; nepředvyplňuje Náměstí Míru.
- Prázdné pole, nulová hodnota od hostitele a starší ručně zadané „Prázdné“ se považují za nezadané. Nově není potřeba vyplňovat žádný zástupný text.
- Pro živá data stačí jeden výběr zastávek a účet Golemio; demo je vypnuto ve výchozím stavu. Při nevyplněném výběru se nezahajuje požadavek.
- Filtry lze oběma směry změnit nebo zrušit bez dalšího síťového požadavku. Skutečné filtry zůstávají striktní; při nulovém výsledku se rozliší nenalezená linka a směr.
- U existující scény po aktualizaci odstraňte staré zástupné hodnoty a uložte; pokud formulář stále používá starý manifest, obnovte webovou administraci a v případě potřeby přidejte widget znovu do scény (účet Golemio nemažte).

## Změny verze 0.1.3

- Opravný kandidát pro stav Widget Loading po vyplnění konfigurace.
- Odstraněno čtení HTTP Date; používají se hodiny Decku. Importy WASM jsou shodné s verzí 0.1.1.
- API limit 20 odjezdů / 60 minut; před parsováním se kontroluje velikost odpovědi (32 KiB) a počet spojů. Nadlimitní odpověď se zobrazí jako chyba.
- Zachováno CIS ID a přednost CIS > GTFS > název, počty odjezdů, rozlišení prázdné odpovědi a offline demo.
- Pokud se objeví Widget Loading, přepněte v administraci na jinou scénu, aktualizujte widget a znovu otevřete scénu. Nesmažte účet Golemio ani neobnovujte tovární nastavení.
- Pro první živý test: CIS ID 62901, ostatní výběry prázdné, Demo vypnuto, přiřazený účet Golemio. Filtry přidávejte až po ověření dat. Pokud jsou všechny časy v minulosti, ověřte hodiny Decku.
- Na skutečném zařízení zatím nebylo potvrzeno, zda změny odstraní zaseknutí. Příčina bez runtime logu není jistá.

## Změny verze 0.1.2

- Přímá podpora CIS ID, diagnostika prázdných dat a názvy zastávek z odpovědi.

## Změny verze 0.1.1

- Tlačítko **ZKUSIT DEMO** přímo na displeji přepne do offline režimu bez uložení v administraci. Demo ignoruje filtry. Tlačítko **ŽIVÁ DATA** režim přepne zpět. Přepnutí bylo dočasné do další změny parametrů nebo restartu widgetu. Od verze 0.1.5 jsou tato tlačítka odstraněna.
- Konkrétní číselné HTTP/SDK chyby na obrazovce, bez zveřejnění obsahu odpovědi a klíče.
- Timeout 20 sekund; požadavek bez komprese.
- Aktualizace zachovává UID původního widgetu. Po instalaci ověřte, že patička zobrazuje v0.1.6.

## 1. Instalace na zařízení

1. V nastavení Decku zkontrolujte aktualizace. Základní otevřený firmware je 26.09;
   nahrávání NAR z webu bylo přidáno až v **balíčcích zobrazovací aplikace 26.10**.
   Doporučuji nejnovější dostupné balíčky (26.11 nebo novější kompatibilní).
2. V zařízení stáhněte horní lištu, zjistěte IP adresu a otevřete webovou administraci
   v lokální síti. Přihlaste se.
3. Na stránce **Display Widgets** vyberte **Install Widget**, potvrďte upozornění na
   neověřený software třetí strany a nahrajte `PID-Departures-0.1.6.nar`.
   Pokud tlačítko chybí, NAR upload z vaší verze není dostupný – aktualizujte
   balíčky běžným způsobem; nepřepisujte kvůli tomu firmware.
4. V editoru scén vyberte PID Departures jako celoplošný widget.
5. Pro test bez API zapněte **Demo režim**. Zobrazí se fiktivní odjezdy; žádný síťový
   požadavek se neprovede. Po testu Demo vypněte.
6. V **Accounts / Connected Accounts** založte účet typu **Generic token**,
   pojmenujte jej Golemio, vložte vlastní klíč z https://api.golemio.cz/api-keys .
   Pokud formulář nabízí omezení povoleného hostitele (egress policy),
   zadejte přesně `api.golemio.cz`. Uložte, otevřete nastavení widgetu a v poli
   **Golemio API** vyberte tento účet. Klíč nepatří do polí nastavení widgetu.
7. Nastavte zastávky a případné filtry; uložte scénu. První odjezdy by se měly
   načíst během několika sekund po otevření scény.

Token nepřidávejte do URL, konfiguračního JSON ani do zdrojového kódu. Widget
obsahuje pouze placeholder `{{ credential.golemio.token }}`, který host SDK
dosazuje do hlavičky X-Access-Token až při HTTPS požadavku. Token nezná ani
program widgetu. Generic token není standardně omezen na hostitele, proto
doporučuji uvedené omezení v účtu, umožňuje-li ho vaše verze.

## 2. Nastavení

| Pole | Příklad | Význam |
|---|---|---|
| Nadpis | Odjezdy domů | Volitelné vlastní označení tabule |
| Zastávky | Náměstí Míru; I. P. Pavlova | Přesné názvy z PID, rozlišují velikost a diakritiku |
| CIS ID | 62901 | Má přednost před GTFS i názvem; vybírá uzel zastávek |
| GTFS ID | dle registru zastávek | Má přednost před názvy; použijte konkrétní nástupiště |
| Linky | 22; A | Prázdné = všechny, jinak přesná označení bez ohledu na velikost písmen |
| Směry | Bílá Hora; Motol | Prázdné = všechny, jinak část cílového názvu bez ohledu na velikost písmen; diakritika zůstává významná |
| Demo režim | vypnuto | Fiktivní data bez API |
| Golemio API | uložený účet | Přihlašovací údaj hostitele |

Hodnoty oddělujte středníkem. Maximálně 10 zastávek/ID v jednom výběru.
Zastávky se stejným názvem mohou existovat i v odlišných obcích; použijte GTFS
ID pro jednoznačný výběr. Registr PID: https://data.pid.cz/stops/json/stops.json .
Příklady názvů jsou pouze ilustrační, neoznačují vaše bydliště.

- Odjezdy se zobrazují podle skutečného předpokládaného času; pokud není
  zpoždění dostupné, použije se jízdní řád a čas je označen ~.
- Zrušené spoje se nezobrazují, uplynulé odjezdy mizí automaticky.
- Zpoždění je v celých minutách; — znamená neznámou hodnotu.
- Barvy linek rozlišují tramvaj, metro a další druhy dopravy; nejde o
  autorizovanou přesnou reprodukci grafiky PID.
- Aktualizace jednou za 30 s; při 429 čeká 120 s. Odpočet jednou za sekundu.
  Po 65 s jsou data označena jako stará, po pěti minutách se skryjí.
- Tato verze stáhne maximálně 20 odjezdů na následujících 60 minut, teprve
  poté provádí filtry. Na velmi vytížených uzlech tak může být vzdálenější
  vyfiltrovaný spoj mimo stažený vzorek. Nezobrazuje výlukové infotexty.
- Demo je výslovně fiktivní a resetuje svůj časový cyklus po 15 minutách.

## 3. Sestavení zdrojů

SDK je z oficiálního repozitáře BraiinsForge/bmc-main, revize
`283080a5961b43777a732291cec282441ea580f4` (stable-26.09, SDK/protokol 0.6.0).
Starší SDK bylo zvoleno kvůli kompatibilitě protokolu major 0. Release 26.10
výslovně uvádí kompatibilitu widgetů 26.09 a 26.11 zachovává importy hostitele.
Přímou instalaci NAR podporují verze balíčků 26.10+.

Na Linuxu nebo macOS s Git, Git LFS a Nixem:

```sh
git clone --branch bmcpkgs/stable-26.09 https://github.com/BraiinsForge/bmc-main.git
cd bmc-main
git checkout 283080a5961b43777a732291cec282441ea580f4
git lfs install
git lfs pull
nix develop
```

Z rozbalené složky tohoto projektu spusťte `tools/build.sh /cesta/k/bmc-main`
v Nix dev shellu. Skript přidá crate do workspace, použije přiložený připnutý
Cargo.lock, spustí testy, sestaví WASM a pokud je dostupný nix-store, vytvoří
instalační NAR. Upravuje pouze čerstvý checkout; nepoužívejte checkout s jinými
rozpracovanými změnami. Pokud má cílový adresář widgetu již soubory,
skript záměrně skončí místo přepsání.

Z rootu bmc-main lze následně zkusit oficiální testbed:
```sh
just wasm::dev pid-departures
```
Testbed vyžaduje nativní GPU/Wayland/EGL knihovny podle dokumentace SDK.
Kód je záměrně nezávislý na síťovém serveru pro domácnost.

## 4. Struktura pro budoucí LED panel

- `src/core.rs`: konfigurace, sestavení URL, rozbor JSON, model Departure
  a Snapshot, výběr/řazení/odpočet; bez importů Braiins SDK, bez síťových
  volání, bez grafiky.
- `src/deck.rs`: hostitelský adaptér, poll, bezpečné credentials, vykreslení.
- `manifest.json`: deklarace výběrů a credential slotu.
- `tests/departures.rs`: deterministické Rust testy.
- `tools/smoke.mjs`: test zkompilovaného WASM s emulací ABI SDK 0.6, bez sítě.
- `tools/build.sh`: sestavení v oficiálním checkoutu.
- `workspace-Cargo.lock`: zamknuté verze závislostí pro tuto revizi SDK.

Pro HUB75 přeneseme core.rs (s chrono, serde_json a form_urlencoded) na
hostitelskou platformu, k níž přidáme vlastní HTTP adaptér a renderer.
Na mikrokontroléru s malou RAM může být potřeba JSON parsovat po jednotlivých
řádcích nebo logiku provozovat na domácím serveru a LED řadiči posílat jen
hotové řádky. Nelze očekávat přímé spuštění Deck WASM na HUB75 řadiči.

## 5. Ověření této verze

- Zkompilováno v Rustu 1.97.1 pro wasm32-unknown-unknown, release optimalizace.
- 16/16 Rust integračních testů úspěšně.
- WASM smoke test: skutečné null parametry, „Prázdné“, nastavení a vymazání filtrů, žádný dotaz bez výběru zastávky, studený start s CIS a účtem, 20 realistických odjezdů, nadlimitní odpověď, konfigurace bez účtu, demo, credential placeholder,
  odpověď 200, odpočet, výpadek 503, vypršení starých dat.
- Manifest prošel JSON Schema z větví 26.09 a 26.11.
- NAR vyroben pomocí nix-archive 0.6.0 (stejná knihovna, kterou 26.11 používá
  při příjmu NAR), rozbalen zpět a ověřeny soubory i příznaky spustitelnosti.
- Launcher se shoduje byte-for-byte s oficiální šablonou 26.11.
- Neověřeno: skutečný Deck, přesný rozpočet instrukcí runtime (fuel), grafický testbed s GPU, živé Golemio s platným
  klíčem, skutečný průchod instalátorem na zařízení. Výsledek proto považujte
  za otestovaný kandidát k první instalaci, ne za ověřený produkční widget.

## 6. Zdroje

- SDK: https://github.com/BraiinsForge/bmc-main/tree/bmcpkgs/stable-26.09
- Aktuální dokumentace nahrávání:
  https://github.com/BraiinsForge/bmc-main/blob/bmcpkgs/stable-26.11/docs/uploading-wasm-widgets.md
- Release notes: https://github.com/BraiinsForge/bmc-main/blob/bmcpkgs/stable-26.11/CHANGELOG.md
- Kompatibilita: https://github.com/BraiinsForge/bmc-main/blob/bmcpkgs/stable-26.11/docs/releases/26.10.md
- Golemio Public Transport API: https://api.golemio.cz/pid/docs/openapi/
- OpenAPI schéma: https://api.golemio.cz/docs/static/vp-output-gateway/openapi.json

Licence: GPL-3.0-or-later, kompatibilní s oficiálním SDK Braiins.
