# Útmutató

Így dolgozhat a Nucleus Workbookkal. Angolul: [guide.md](guide.md).

A **félkövér** szavak a program saját feliratai. A képeken a program angolul látszik.

## A munkafüzet

A kezdőlapon az **Új munkafüzet** üreset kezd, a **Megnyitás…** egy meglévőt nyit meg. A **Kezdés sablonból** alatt olyanok vannak, amelyek már
számolnak is: készlet, amely a mozgásokból számolja magát, rendelések összegekkel, munkaidő, bevétel és kiadás, feladatok.

![Sablonból kezdett rendelések](screenshots/template.png)

Egy munkafüzet egyetlen fájl, a vége `.ncwb`. A **Fájl › Mentés** oda írja, ahová kéri, a **Fájl › Mentés magától** pedig minden módosítás után ment. Ha a
gép mentés előtt leáll, a kezdőlap a **Legutóbb nem mentett munka** alatt felkínálja a munkáját.

A **Fájl › Jelszó…** lezárja a fájlt. Jelszó nélkül senki sem tudja megnyitni, és a jelszót visszaszerezni sem lehet, mi sem tudjuk: őrizze biztos helyen.

## Oszlopok

Egy oszlop egyféle dolgot tartalmaz. A neve melletti kis nyíl menüjében a **Mit tartalmaz…** állítja be: szöveg, szám, dátum, igen vagy nem, vagy egy lista eleme.
Ami nem illik bele, arról a program azonnal szól.

- **Szabályok…**: maradhat-e üresen, mi a legkisebb és a legnagyobb érték, miből lehet választani. A **Csak ami ebben az oszlopban szerepel** alatt egy
  másik lap oszlopát adhatja meg: ekkor csak az írható be, ami ott megvan, például vevőnek csak a vevők egyike.
- **Másik oszlop áthozása…**: megmutatja, ami ott hozzá tartozik, például a vevő címét.
- A **Rendezés növekvő sorrendbe**, a **Szűrés…** és az **Oszlop elrejtése** csak azon változtat, amit lát. A **Nézetek** név alatt megőriz egy ilyen elrendezést.

## Képletek

Írjon egy cellába `=` jelet, utána az oszlopok nevét: `=Ár * Mennyiség`. Ez az egész oszlopra érvényes lehet, az új sorokra is. Írás közben a program felkínálja a neveket és
a függvényeket, egy cellára kattintva pedig beírja az oszlopa nevét. A lap fölötti sor melletti `fx` az összes függvényt felsorolja, példákkal.

![Képlet írás közben](screenshots/formula.png)

- Ami egy másik lapon van: `=SZUMHA(Rendelések[Vevő]; Név; Rendelések[Összesen])`. A több szóból álló név szögletes zárójelben áll: `[Nyitó készlet]`.
- Az **Összegzés az oszlop alatt…** összeget, átlagot vagy saját képletet tesz az oszlop alá.
- Ha egy cella nem számolható ki, rámutatva megmondja, miért. A többi attól még kiszámolódik, az összegek pedig jelzik, mi maradt ki belőlük.
- Ha szabadon, cellánként számolna, `A1` és `B2` módra, arra való az **Új számolólap**.

## Kinézet

A lap fölötti gombokkal állítható a betű, a szín, a szegély és a számok alakja, a kijelölt cellákra, sorokra vagy oszlopokra. A **Feltételes formázás** ott színez
cellát vagy egész sort, ahol valami teljesül, például lejárt egy határidő. A **Védelem és számítás** cellákat zárol, értékeket rejt el, vagy kihagy cellákat az összegekből.

## Excelből és vissza

A **Fájl › Importálás ebbe a munkafüzetbe…** Excel-, CSV- és JSON-fájlt fogad. Mielőtt bármi bekerülne, látja, hogyan olvasta be a program, és mi benne a szokatlan. Ha ugyanaz a fájl a
következő hónapban újra megjön, csak az változik, ami eltér. A **Fájl › Exportálás…** Excel-, CSV-, JSON- vagy SQL-fájlt ír.

![Egy fájl importálás előtt](screenshots/import.png)

Az **Adatforrás…** egy adatbázis tábláját vagy egy másik munkafüzetet mutat lapként, és kérésre vagy magától újra beolvassa.

## Az egész egyben

- Az **Összesítés és diagram** csoportokba szedi a sorokat: a rendeléseket hónapok, a készletet helyek szerint. Követi az adatokat.
- A **Nézetek › Új lap abból, ami látszik…** egy másik lap néhány sorából és oszlopából készít lapot, például a még ki nem fizetett rendelésekből. A sorok
  ugyanazok: amit az egyikbe ír, a másikban is ott van. Hogy mi látszik rajta, a **Nézetek › Mit mutasson ez a lap…** alatt változtathatja meg.
- Az **Űrlap** egyszerre egy sort mutat, így könnyebb kitölteni. A **Továbbiak** alatt ott az **Űrlap szerkesztése…**: mi legyen rajta, milyen
  sorrendben, saját címekkel és segítő szövegekkel. Aki a munkafüzetet használja, mind így látja.
- A **Címkék és levelek a sorokból** minden sorból egy címkét vagy levelet készít.
- A **Fájl › Mentés PDF-ként…** és a **Fájl › Nyomtatás…** papírra teszi a lapot.

![Lap egy másik lap néhány sorából](screenshots/slice.png)

![Összesítés a diagramjával](screenshots/summary.png)

## Vissza

A **Visszavonás** sok lépésen át visszavonja, amit tett. A **Fájl › Korábbi állapotok…** alatt látja, milyen volt a munkafüzet régebben: megnézheti, visszatérhet rá, vagy megnézheti,
**Mi változott** azóta, és cellánként is visszaállíthatja. A **Fájl › Összehasonlítás egy fájllal…** ugyanezt teszi egy másik fájllal.

## Közösen

A **Fájl › Megosztás…** után mások is dolgozhatnak ugyanabban a munkafüzetben. Az Ön gépén marad, vagy egy saját, mindig bekapcsolt gépén: nincs közte a mi szolgáltatásunk.

1. Ossza meg, majd a **Meghívás** után válassza ki, mit tehet az illető, és küldje el neki a hivatkozást. Egyszer használható, 7 napig. Úgy küldje, hogy más ne lássa.
2. Az illető a kezdőlapon a **Csatlakozás** gombra kattint, és beilleszti.

![Kikkel közös egy munkafüzet](screenshots/people.png)

A módosításokat mindenki azonnal látja. Kapcsolat nélkül is mindenki dolgozhat tovább, és később kiegyenlítődik; ha ketten ugyanazt a cellát írták át, a másodikat megkérdezi a program.
A **Fájl › Ki mit módosított…** megmondja, ki mit tett. Amíg az Ön gépe ki van kapcsolva, a többiek a saját másolatukon dolgoznak tovább, de egymás módosításait csak akkor látják, ha a gép újra bekapcsolt.

Szerepkörök: a **Tulajdonos** azt is eldönti, ki csatlakozhat, a **Szerkesztő** mindent módosíthat, a **Beküldő** űrlappal vihet fel sorokat, az **Olvasó** csak nézheti.

## Asszisztens

A lap melletti **Asszisztens** válaszol az adatokról feltett kérdésekre, képletet ír, és módosításokat javasol. Addig ki van kapcsolva, amíg ki nem választja, ki válaszoljon: egy szolgáltató
a saját API-kulcsával, vagy egy modell a saját gépén. Egy munkafüzetet csak akkor lát, ha ahhoz külön engedélyt ad, és maga semmit sem módosít: minden javaslatot Ön néz át, és Ön fogad el.
Az oszlop menüjében az **Asszisztensek nem kapják meg** megtartja magának azt az oszlopot. Szolgáltató esetén, amit az asszisztens elolvas, elhagyja a gépét.

## Telefonon és böngészőben

Ott is ugyanúgy működik, két különbséggel. A munkafüzeteket maga a program őrzi: a kezdőlap az **Ezen az eszközön** vagy **Ebben a böngészőben** cím alatt sorolja fel őket. Amit máshol is
szeretne használni, azt onnan küldheti tovább: böngészőben **Másolat letöltése**, telefonon **Másolat küldése vagy mentése…**.

Telefonon egy koppintás kijelöli a cellát, még egy megnyitja írásra. Tartsa rajta az ujját, és húzza el, ha többet jelölne ki, vagy engedje fel a menühöz.

A böngésző törölheti, amit egy oldal őriz, például ha Ön törli az adatait: ami fontos, arról kell egy **Másolat letöltése**. Egyszerre egy lapon használja.

![Rendelés telefonon, az űrlappal kitöltve](screenshots/phone-form.png)

## Ha valami baj van

A program megmondja, mi történt, és mit lehet tenni. Ha ő maga hibázik, szóljon nekünk: **Névjegy és licencek › Hiba bejelentése**. Senki adatait ne küldje el vele;
jobb néhány kitalált sor, amelyen látszik a hiba.
