# Operatori

Otto operatori originali. Condividono scheletro (23 ossa) e hitbox, quindi nessuno e' piu' facile da colpire:
cambiano corporatura, abiti ed equipaggiamento. L'operatore e' `id % 8`; la fascia al braccio sinistro ha il
colore del giocatore. Altezze reali con gli stivali (1,80 m = 56 unita').

| # | Nome | Altezza | Corporatura, eta' | Abiti e colori | Equipaggiamento | Da lontano |
|---|---|---|---|---|---|---|
| 0 | Faro | 1,80 | atletico, 30 | mimetica a macchie verde bosco, stivali marroni | elmetto alto sulle orecchie, cuffie, portapiastre oliva, tre caricatori, radio | elmetto tondo con cuffie sporgenti |
| 1 | Masso | 1,84 | massiccio, 40 | tuta grigio ardesia, passamontagna nero | elmetto chiuso, collare e spallacci balistici, piastra spessa | blocco largo, spalle quadrate, niente collo |
| 2 | Duna | 1,78 | asciutto, 35 | mimetica sabbia, sciarpa ampia | cappello a tesa, occhiali da sole, pettorina leggera, borraccia | tesa larga e sciarpa gonfia |
| 3 | Edera | 1,74 | snella, 28 | giacca verde scuro con cappuccio alzato, mezzo volto coperto | pettorina bassa, zaino piccolo | cappuccio a punta, spalle strette |
| 4 | Ombra | 1,80 | atletico, eta' coperta | tuta nera, passamontagna | visore binoculare alzato, portapiastre sottile, fondina alla coscia | tutto scuro, sporgenza sulla fronte |
| 5 | Brina | 1,79 | robusto, 38 | giacca imbottita bianca e grigia, cappuccio abbassato | elmetto bianco, maschera da neve, zaino | chiaro, busto gonfio, visiera larga |
| 6 | Corsaro | 1,82 | atletico, 45, barba | maglia blu notte con maniche rimboccate, calzoni grigi | basco amaranto, cuffie, pettorina nera | basco inclinato e avambracci nudi |
| 7 | Ruggine | 1,77 | asciutto, 55, barba grigia | camicia a quadri ruggine, jeans, stivali di cuoio | berretto con visiera, gilet marrone, tracolla, zaino | visiera, camicia calda, jeans chiari |

## Misure comuni (posa di guardia)
Ginocchia flesse, busto avanti: elmetto a 54-55 unita', occhi a 48, mento a 44, spalle a 42, inguine a 26.
Petto con giubbotto largo 13 e profondo 10; stivali distanti 10. Guanti chiusi sull'arma.

## Scheletro
bacino, lombi, torace, collo, testa; per lato: clavicola, braccio, avambraccio, polso (torsione), mano, dita,
coscia, stinco, piede. Fino a 4 pesi per vertice, sfumati alle articolazioni; giubbotto, elmetto e tasche sono
quasi rigidi. Le matrici vanno alla GPU come 3 vec4 per osso (`src/skin.rs`, `src/shaders/skin.vert`).

## Hitbox (`src/hitbox.rs`)
Solo per i colpi istantanei. Capsule per testa, torso, braccia (che seguono la mira) e gambe (falcata lungo la
velocita', raccolte in volo), calcolate da posizione, sguardo e velocita': uguali per tutti e senza animazione
grafica di mezzo. Danno: testa come prima (x1,5; cecchino letale), torso e braccia pieno, gambe x0,85 tranne il
cecchino, che resta a 2 colpi. Proiettili, esplosioni e movimento usano sempre il volume 32 x 56 x 32.

## Rifare i modelli
`python3 tools/characters/genera.py [numero ...]` (numpy, scipy, scikit-image, Pillow; Blender per semplificazione e UV)
scrive `assets/gfx/characters/op<n>.bin` e le texture. Le forme stanno in `corpo.py` e `operatori.py`.
Foto di controllo: `quacher --operatori out.png <operatore|-1> <posa> <metri> <gradi> [arma]`.
