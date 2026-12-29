"""Pezzi riusabili per costruire le mappe di Quacher (1 unita' = 1 m circa, Y in alto, z verso il basso della pianta).

Lati: N = verso -z, S = verso +z, O = verso -x, E = verso +x.
Le misure in pianta sono sempre (x0, z0, x1, z1); le quote y0, y1.
"""
import math

CEMENTO, CEMENTO_SPORCO, BEIGE, BIANCO, AZZURRO, VERDE, MATTONI, ARENARIA, PIETRA, ASFALTO, LASTRICATO, PIASTRELLE, MARMO, \
    ASSI, CASSA, CONT_BLU, CONT_ROSSO, RUGGINE, LAMIERA, GRIGLIATO, ACCIAIO, GIALLO, TERRA, SABBIA, GHIAIA, ERBA, NEVE, \
    GHIACCIO, ROCCIA, TEGOLE, MOQUETTE, CARTONGESSO, CONTROSOFFITTO, VETRO, LEGNO_SCURO, GOMMA = range(1, 37)

# lato -> angolo di un arredo che guarda da quella parte (0 = +z)
GRADI = {'S': 0, 'O': 90, 'N': 180, 'E': 270}
SOLIDI = 'brqRQ'


def r2(v):
    return round(v * 100) / 100


class Mappa:
    def __init__(self, nome, z, ambiente):
        self.nome, self.z, self.ambiente = nome, z, ambiente
        self.el = []        # (tipo, nome, [x, y, z, ...])
        self.zone = []      # etichette per la pianta
        self.squadre = self.speciale = False  # squadre: spawn vicini; speciale: surf e vuoto, niente controlli di percorso
        self.auto, self.spawn_alto = 0, .2       # spawn da distribuire in automatico

    # ------------------------------------------------------------ elementi
    def _agg(self, tipo, nome, *n):
        e = (tipo, nome, [r2(v) for v in n])
        if tipo != 'd' or e not in self.el:  # i montanti d'angolo di due ringhiere coincidono
            self.el.append(e)

    def b(self, x0, z0, x1, z1, y0, y1, mat, tipo='b'):
        assert x1 > x0 and z1 > z0 and y1 > y0, f'{self.nome}: blocco vuoto {(x0, z0, x1, z1, y0, y1)}'
        # le misure sono differenze di quote gia' arrotondate: i blocchi vicini combaciano al centesimo
        x0, z0, x1, z1, y0, y1 = map(r2, (x0, z0, x1, z1, y0, y1))
        n = [x0, y0, z0, x1 - x0, y1 - y0, z1 - z0]
        self._agg(tipo, '', *(n if tipo == 'c' else n + [mat]))

    def d(self, x0, z0, x1, z1, y0, y1, mat):
        self.b(x0, z0, x1, z1, y0, y1, mat, 'd')

    def c(self, x0, z0, x1, z1, y0, y1):
        self.b(x0, z0, x1, z1, y0, y1, 0, 'c')

    def p(self, nome, x, z, verso=0, y=0):
        self._agg('p', nome, x, y, z, GRADI.get(verso, verso) % 360)

    def pp(self, nome, verso, *punti, y=0):
        for x, z in punti:
            self.p(nome, x, z, verso, y)

    def s(self, *punti):
        for q in punti:
            x, z, y = (*q, 0)[:3]
            self._agg('s', '', *((x, y, z) if y else (x, z)))

    def oggetti(self, vita=(), scudo=(), munizioni=()):
        for tipo, lista in (('h', vita), ('a', scudo), ('m', munizioni)):
            for q in lista:
                x, z, y = (*q, 0)[:3]
                self._agg(tipo, '', x, y, z)

    def sito(self, x0, z0, x1, z1, y=0, alto=2.8, mat=GIALLO):
        """Sito della bomba (il primo e' A), segnato a terra da una cornice di vernice."""
        self._agg('S', '', x0, y, z0, x1 - x0, alto, z1 - z0)
        l = .14
        for r in ((x0, z0, x1, z0 + l), (x0, z1 - l, x1, z1), (x0, z0 + l, x0 + l, z1 - l), (x1 - l, z0 + l, x1, z1 - l)):
            self.d(*r, y, y + .02, mat)

    def locali(self, xs, zs, righe, y, h, porte, mat=CARTONGESSO, fuori=None, t=.3, telaio=LEGNO_SCURO, libero='', cornici=True, morbidi='', duri=''):
        """Piano di stanze da una pianta di lettere: una riga per fascia di z, una lettera per colonna; '.' = esterno.
        Tra lettere diverse nasce un muro; con `fuori` = None quelli verso l'esterno non si fanno (ci sono gia'),
        `cornici` = False lascia nude le finestre;
        `morbidi` = 'AB CD': i muri tra quelle stanze sono di cartongesso e in CQB si bucano; `duri` = quelli che invece restano in piedi;
        con `libero` = 'E' manca solo quello a est della pianta.
        porte = 'AB' porta tra A e B, '=AB' varco largo, '~AB' finestra scavalcabile, '#AB' vetrata chiusa, seguite se serve
        dal lato di A (N S O E) e dalla posizione lungo il muro (0..1, di norma .5): '~A. N .3'."""
        nr, nc = len(righe), len(righe[0])
        assert len(xs) == nc + 1 and len(zs) == nr + 1 and all(len(r) == nc for r in righe), f'{self.nome}: pianta e misure non combaciano'
        cella = lambda i, j: righe[j][i] if 0 <= i < nc and 0 <= j < nr else '.'
        # segmenti unitari di muro: V[i][j] sulla linea xs[i] nella fascia j, H[i][j] sulla linea zs[j] nella colonna i
        def tipo(a, b):
            if a == b: return None
            if '.' in (a, b): return fuori
            for coppie, m in ((morbidi, CARTONGESSO), (duri, BIANCO)):
                if a + b in coppie.split() or b + a in coppie.split(): return m
            return mat
        V = {(i, j): tipo(cella(i - 1, j), cella(i, j)) for i in range(nc + 1) for j in range(nr)}
        H = {(i, j): tipo(cella(i, j - 1), cella(i, j)) for i in range(nc) for j in range(nr + 1)}
        for k in V:
            if k[0] == 0 and 'O' in libero or k[0] == nc and 'E' in libero: V[k] = None
        for k in H:
            if k[1] == 0 and 'N' in libero or k[1] == nr and 'S' in libero: H[k] = None
        esterno = lambda i, j, vert: '.' in ((cella(i - 1, j), cella(i, j)) if vert else (cella(i, j - 1), cella(i, j)))
        # aperture, sulla linea piu' lunga condivisa dalle due stanze
        buchi = {}
        for voce in porte:
            stile = voce[0] if voce[0] in '=~#' else '-'
            pezzi = voce.lstrip('=~#').split()
            (a, b), lato, posto = pezzi[0], None, .5
            for p in pezzi[1:]:
                if p in ('N', 'S', 'O', 'E'): lato = p
                else: posto = float(p)
            tratti = []
            for i in range(nc + 1):     # linee verticali
                for l, (p, q) in (('E', (a, b)), ('O', (b, a))):
                    j = 0
                    while j < nr:
                        k = j
                        while k < nr and cella(i - 1, k) == p and cella(i, k) == q: k += 1
                        if k > j and lato in (None, l): tratti.append((zs[k] - zs[j], 'V', i, zs[j], zs[k]))
                        j = max(k, j + 1)
            for j in range(nr + 1):
                for l, (p, q) in (('S', (a, b)), ('N', (b, a))):
                    i = 0
                    while i < nc:
                        k = i
                        while k < nc and cella(k, j - 1) == p and cella(k, j) == q: k += 1
                        if k > i and lato in (None, l): tratti.append((xs[k] - xs[i], 'H', j, xs[i], xs[k]))
                        i = max(k, i + 1)
            assert tratti, f'{self.nome}: {voce}: le stanze non si toccano'
            _, dove, linea, da, a_ = max(tratti)
            largo, sotto, sopra = {'-': (1.8, 0, 2.5), '=': (3.2, 0, 2.7), '~': (2.2, .9, 2.5), '#': (3.0, .8, 2.5)}[stile]
            largo = min(largo, a_ - da - .7)
            c = da + largo / 2 + .35 + (a_ - da - largo - .7) * posto
            buchi.setdefault((dove, linea), []).append((c - largo / 2, c + largo / 2, sotto, sopra, stile))
        s = t / 2
        def padrone(i, j):
            v = [k for k in ((i, j - 1), (i, j)) if V.get(k) is not None]
            o = [k for k in ((i - 1, j), (i, j)) if H.get(k) is not None]
            if not v: return 'H'
            if len(o) == 2 and all(esterno(*k, False) for k in o) and not any(esterno(*k, True) for k in v): return 'H'
            return 'V'
        def stendi(vert, linea, m, da, a):
            ap = [q for q in buchi.get(('V' if vert else 'H', linea), []) if q[0] >= da - 1e-6 and q[1] <= a + 1e-6]
            c = xs[linea] if vert else zs[linea]
            r = (c - s, da, c + s, a) if vert else (da, c - s, a, c + s)
            self.muro(*r, y, y + h, m, [q[:4] for q in ap], telaio=telaio, nude=[q[:4] for q in ap if q[4] == '~' and not cornici])
            for q in ap:
                if q[4] == '#':
                    r = (c - .03, q[0], c + .03, q[1]) if vert else (q[0], c - .03, q[1], c + .03)
                    self.b(*r, y + q[2], y + q[3], VETRO)
        for i in range(nc + 1):
            j = 0
            while j < nr:
                m = V[i, j]
                if m is None: j += 1; continue
                k = j
                while k < nr and V[i, k] == m and (k == j or padrone(i, k) == 'V'): k += 1
                da = zs[j] + (-s if padrone(i, j) == 'V' and not (j and V[i, j - 1] is not None) else (0 if padrone(i, j) == 'V' else s))
                a = zs[k] + (s if padrone(i, k) == 'V' and not (k < nr and V[i, k] is not None) else (0 if padrone(i, k) == 'V' else -s))
                stendi(True, i, m, da, a)
                j = k
        for j in range(nr + 1):
            i = 0
            while i < nc:
                m = H[i, j]
                if m is None: i += 1; continue
                k = i
                while k < nc and H[k, j] == m and (k == i or padrone(k, j) == 'H'): k += 1
                stendi(False, j, m, xs[i] + (s if padrone(i, j) == 'V' else -s), xs[k] + (-s if padrone(k, j) == 'V' else s))
                i = k

    def spezza(self, a, b, h, mat, *dove, y=0, asse='x', passo=2.5):
        """Due spallette sfalsate in un corridoio largo da `a` a `b`: si passa a zig-zag e non si vede dall'altra parte."""
        l = (b - a) / 2 + .1
        for k in dove:
            for q, (p0, p1) in ((k, (a, a + l)), (k + passo, (b - l, b))):
                self.b(*((q, p0, q + .3, p1) if asse == 'x' else (p0, q, p1, q + .3)), y, y + h, mat)

    def partenze(self, tipo, *zone):
        """Zone di partenza CQB da sei posti: (x, z[, y[, 'z']]) = primo angolo; 'z' le mette in lungo lungo z."""
        for q in zone:
            x, z, y, verso = (*q, *(0, 'x')[len(q) - 2:])
            for i in range(3):
                for j in range(2):
                    a, b = i * 2.4, j * 2.6
                    self._agg(tipo, '', *((x + a, y, z + b) if verso == 'x' else (x + b, y, z + a)))

    def salto(self, x, y, z, tx, ty, tz):
        self._agg('j', '', x, y, z, tx, ty, tz)

    def zona(self, testo, x, z):
        self.zone.append((testo, x, z))

    # ------------------------------------------------------------ terreno
    def pavimento(self, rett, mat, toppe=(), y=0, spessore=1):
        """Un pavimento unico tagliato attorno alle toppe (x0, z0, x1, z1, mat): niente facce sovrapposte. mat None = buco."""
        pezzi = [rett]
        for t in toppe:
            nuovi = []
            for a in pezzi:
                nuovi += sottrai(a, t[:4])
            pezzi = nuovi
        for a in pezzi:
            self.b(*a, y - spessore, y, mat)
        for i, t in enumerate(toppe):
            resto = [t[:4]]
            for u in toppe[i + 1:]:
                resto = [q for a in resto for q in sottrai(a, u[:4])]
            if t[4] is not None:
                for a in resto:
                    self.b(*a, y - spessore, y, t[4])

    def confine(self, r, alto=30):
        """Muri invisibili attorno all'area di gioco (semilato r, oppure (x, z))."""
        x, z = r if isinstance(r, tuple) else (r, r)
        self.c(-x - 1, -z - 1, -x, z + 1, 0, alto)
        self.c(x, -z - 1, x + 1, z + 1, 0, alto)
        self.c(-x, -z - 1, x, -z, 0, alto)
        self.c(-x, z, x, z + 1, 0, alto)

    # ------------------------------------------------------------ muri
    def muro(self, x0, z0, x1, z1, y0, y1, mat, ap=(), telaio=None, vetro=False, nude=()):
        """Muro dritto con aperture (da, a, sotto, sopra): da/a lungo il muro in coordinate mappa, quote relative a y0.
        telaio = materiale di stipiti, architrave e davanzale; `nude` = aperture senza telaio."""
        lungo_x = x1 - x0 >= z1 - z0
        def tratto(a, b, q0, q1, m=mat, cresce=0, tipo='b'):
            if b - a < 0.005 or q1 - q0 < 0.005:
                return
            if lungo_x:
                self.b(a, z0 - cresce, b, z1 + cresce, q0, q1, m, tipo)
            else:
                self.b(x0 - cresce, a, x1 + cresce, b, q0, q1, m, tipo)
        ini, fine = (x0, x1) if lungo_x else (z0, z1)
        q = ini
        for (a, b, sotto, sopra) in sorted(ap):
            assert a >= q - 1e-6 and b <= fine + 1e-6, f'{self.nome}: apertura {(a, b)} fuori dal muro {(x0, z0, x1, z1)}'
            tratto(q, a, y0, y1)
            tratto(a, b, y0, y0 + sotto)
            tratto(a, b, y0 + sopra, y1)
            if telaio is not None and (a, b, sotto, sopra) not in nude:
                f, s = 0.12, 0.06
                tratto(a, a + f, y0 + sotto, y0 + sopra, telaio, s, 'd')
                tratto(b - f, b, y0 + sotto, y0 + sopra, telaio, s, 'd')
                tratto(a + f, b - f, y0 + sopra - f, y0 + sopra, telaio, s, 'd')
                if sotto > 0:
                    tratto(a + f, b - f, y0 + sotto, y0 + sotto + 0.08, telaio, s + 0.06, 'd')
            if vetro and sotto > 0:
                mezzo = (z0 + z1) / 2 if lungo_x else (x0 + x1) / 2
                if lungo_x:
                    self.b(a, mezzo - 0.03, b, mezzo + 0.03, y0 + sotto, y0 + sopra, VETRO)
                else:
                    self.b(mezzo - 0.03, a, mezzo + 0.03, b, y0 + sotto, y0 + sopra, VETRO)
            q = b
        tratto(q, fine, y0, y1)

    def stanza(self, rett, y0, y1, mat, ap=None, t=0.4, telaio=None, vetro=False):
        """Quattro muri dentro il rettangolo esterno. ap = {'N': [...], 'S': ..., 'O': ..., 'E': ...}."""
        x0, z0, x1, z1 = rett
        ap = ap or {}
        k = dict(telaio=telaio, vetro=vetro)
        self.muro(x0, z0, x1, z0 + t, y0, y1, mat, ap.get('N', ()), **k)
        self.muro(x0, z1 - t, x1, z1, y0, y1, mat, ap.get('S', ()), **k)
        self.muro(x0, z0 + t, x0 + t, z1 - t, y0, y1, mat, ap.get('O', ()), **k)
        self.muro(x1 - t, z0 + t, x1, z1 - t, y0, y1, mat, ap.get('E', ()), **k)

    def tetto(self, rett, y, mat, sporge=0.3, spesso=0.3, parapetto=None, h=0.9, varchi=None):
        """Solaio piano; parapetto = materiale, varchi = {'N': [(a, b)]} interruzioni del parapetto."""
        x0, z0, x1, z1 = rett
        x0, z0, x1, z1 = x0 - sporge, z0 - sporge, x1 + sporge, z1 + sporge
        self.b(x0, z0, x1, z1, y, y + spesso, mat)
        if parapetto is not None:
            v = {k: [(a, b, 0, h) for a, b in l] for k, l in (varchi or {}).items()}
            self.stanza((x0, z0, x1, z1), y + spesso, y + spesso + h, parapetto, v, t=0.25)

    def solaio(self, rett, y0, y1, mat, buchi=()):
        """Piano orizzontale con vani scala (x0, z0, x1, z1)."""
        pezzi = [rett]
        for t in buchi:
            pezzi = [q for a in pezzi for q in sottrai(a, t)]
        for a in pezzi:
            self.b(*a, y0, y1, mat)

    def palazzo(self, rett, h, mat, fascia=CEMENTO, zoccolo=CEMENTO_SPORCO, finestre='', piani=1, passo=3.2, arredo='finestra', y0=0, porta=None, limite=None):
        """Edificio pieno: zoccolo, corpo, cornicione, finestre sui lati indicati. porta = (lato, posizione[, materiale])."""
        x0, z0, x1, z1 = rett
        q = y0
        if zoccolo:
            self.b(x0 - .1, z0 - .1, x1 + .1, z1 + .1, y0, y0 + .5, zoccolo)
            q += .5
        self.b(x0, z0, x1, z1, q, y0 + h - .4, mat)
        self.b(x0 - .25, z0 - .25, x1 + .25, z1 + .25, y0 + h - .4, y0 + h, fascia)
        alto = (h - .4) / piani
        for lato in finestre:
            a, b = (x0, x1) if lato in 'NS' else (z0, z1)
            n = int((b - a - 1.2) // passo)
            for piano in range(piani):
                for i in range(n):
                    k = (a + b) / 2 + (i - (n - 1) / 2) * passo
                    if limite and abs(k) > limite:
                        continue
                    if porta and porta[0] == lato and piano == 0 and abs(k - porta[1]) < 2:
                        continue
                    self.su_parete(arredo, rett, lato, k, y0 + piano * alto + min(1, alto * .3))
        if porta:
            self.portone(rett, *porta)

    def portone(self, rett, lato, k, mat=LEGNO_SCURO, largo=1.4, alto=2.5, cornice=PIETRA, y0=0):
        """Porta chiusa su un muro pieno: cornice e anta, solo visive."""
        x0, z0, x1, z1 = rett
        for l, a, i, s, m in ((largo + .4, alto + .2, 0, .13, cornice), (largo, alto, .06, .17, mat)):
            r = {'N': (k - l / 2, z0 - s, k + l / 2, z0 - i), 'S': (k - l / 2, z1 + i, k + l / 2, z1 + s),
                 'O': (x0 - s, k - l / 2, x0 - i, k + l / 2), 'E': (x1 + i, k - l / 2, x1 + s, k + l / 2)}[lato]
            self.d(*r, y0, y0 + a, m)

    def quinta(self, lato, a, b, fronte, h, mat, fondo=56, **k):
        """Palazzo di sfondo lungo il bordo: da a a b, facciata a `fronte` dal centro, verso l'interno."""
        r = {'N': (a, -fondo, b, -fronte), 'S': (a, fronte, b, fondo), 'O': (-fondo, a, -fronte, b), 'E': (fronte, a, fondo, b)}[lato]
        self.quinte = getattr(self, 'quinte', 0) + 1
        h += self.quinte * .03  # quote tutte diverse: agli angoli i cornicioni si incrociano
        self.palazzo(r, h, mat, limite=abs(fronte) - 1, passo=k.pop('passo', 4.8), finestre={'N': 'S', 'S': 'N', 'O': 'E', 'E': 'O'}[lato] if k.pop('luci', True) else '', zoccolo=k.pop('zoccolo', None), **k)

    def su_parete(self, nome, rett, lato, k, y, fuori=0.0):
        """Arredo appoggiato alla faccia `lato` di un rettangolo, alla coordinata k."""
        x0, z0, x1, z1 = rett
        x, z = {'N': (k, z0 - fuori), 'S': (k, z1 + fuori), 'O': (x0 - fuori, k), 'E': (x1 + fuori, k)}[lato]
        self.p(nome, x, z, lato, y)

    # ------------------------------------------------------------ salite
    def scala(self, x0, z0, x1, z1, y0, y1, verso, mat, piena=None, alzata=0.5):
        """Scala da y0 a y1 che sale verso N/S/E/O; piena = materiale del riempimento sotto i gradini."""
        n = math.ceil((y1 - y0) / alzata - 1e-6)
        h = (y1 - y0) / n
        lung = (x1 - x0) if verso in 'EO' else (z1 - z0)
        t = lung / n
        assert h <= .5601 and t >= .4, f'{self.nome}: scala troppo ripida {(x0, z0, x1, z1)}'
        for k in range(n):
            a, b = k * t, (k + 1) * t
            q0, q1 = y0 if k == 0 and y0 else y0 + (k - 1) * h, y0 + (k + 1) * h  # a terra il primo affonda nel pavimento
            r = {'E': (x0 + a, z0, x0 + b, z1), 'O': (x1 - b, z0, x1 - a, z1),
                 'S': (x0, z0 + a, x1, z0 + b), 'N': (x0, z1 - b, x1, z1 - a)}[verso]
            self.b(*r, q0, q1, mat)
        if piena:
            i = .04
            r = {'E': (x0 + t, z0 + i, x1 - i, z1 - i), 'O': (x0 + i, z0 + i, x1 - t, z1 - i),
                 'S': (x0 + i, z0 + t, x1 - i, z1 - i), 'N': (x0 + i, z0 + i, x1 - i, z1 - t)}[verso]
            self.rampa(*r, y0, y1 - h, verso, piena)

    def rampa(self, x0, z0, x1, z1, y0, y1, verso, mat):
        """Cuneo pieno che sale verso N/S/E/O."""
        self.b(x0, z0, x1, z1, y0, y1, mat, {'N': 'r', 'O': 'q', 'S': 'R', 'E': 'Q'}[verso])

    def ringhiera(self, x0, z0, x1, z1, y, mat=ACCIAIO, h=1.0, passo=3.0):
        """Corrimano solido (si puo' saltare), corrente basso e montanti."""
        lungo_x = x1 - x0 >= z1 - z0
        a, b = (x0, x1) if lungo_x else (z0, z1)
        c = z0 if lungo_x else x0
        def tratto(p, q, y0, y1, s, tipo):
            if lungo_x: self.b(p, c - s, q, c + s, y0, y1, mat, tipo)
            else: self.b(c - s, p, c + s, q, y0, y1, mat, tipo)
        tratto(a, b, y + h - .08, y + h, .04, 'b')
        tratto(a, b, y + h * .5, y + h * .5 + .05, .02, 'd')
        n = max(1, round((b - a - .1) / passo))
        for i in range(n + 1):
            k = a + .05 + (b - a - .1) * i / n
            tratto(k - .035, k + .035, y, y + h - .08, .035, 'd')

    def passerella(self, x0, z0, x1, z1, y, mat=GRIGLIATO, lati='', trave=ACCIAIO, pali=()):
        """Camminamento sospeso con longheroni, ringhiere sui lati indicati e pali di sostegno (x, z)."""
        self.b(x0, z0, x1, z1, y - .15, y, mat)
        if x1 - x0 >= z1 - z0:
            for k in (z0, z1 - .14): self.d(x0, k, x1, k + .14, y - .45, y - .15, trave)
        else:
            for k in (x0, x1 - .14): self.d(k, z0, k + .14, z1, y - .45, y - .15, trave)
        self.ringhiere((x0, z0, x1, z1), y, lati, trave)
        for x, z in pali:
            self.b(x - .15, z - .15, x + .15, z + .15, 0, y - .45, trave)

    def ringhiere(self, rett, y, lati, mat=ACCIAIO, **k):
        x0, z0, x1, z1 = rett
        for l in lati:
            self.ringhiera(*{'N': (x0, z0 + .05, x1, z0 + .05), 'S': (x0, z1 - .05, x1, z1 - .05),
                             'O': (x0 + .05, z0, x0 + .05, z1), 'E': (x1 - .05, z0, x1 - .05, z1)}[l], y, mat, **k)

    def tettoia(self, x0, z0, x1, z1, y, mat=LAMIERA, pali=ACCIAIO, passo=5, lati='NS'):
        """Copertura leggera su pali."""
        self.b(x0, z0, x1, z1, y, y + .12, mat)
        self.d(x0 + .1, z0 + .1, x1 - .1, z0 + .25, y - .25, y, pali)
        self.d(x0 + .1, z1 - .25, x1 - .1, z1 - .1, y - .25, y, pali)
        n = max(1, round((x1 - x0 - .6) / passo))
        for i in range(n + 1):
            x = x0 + .3 + (x1 - x0 - .6) * i / n
            for l in lati:
                z = z0 + .3 if l == 'N' else z1 - .3
                self.b(x - .1, z - .1, x + .1, z + .1, 0, y - .25, pali)

    def guscio(self, rett, h, muri, pavimento, soffitto=CONTROSOFFITTO, ap=None, t=.5, **k):
        """Involucro di un interno: pavimento, muri esterni e soffitto."""
        x0, z0, x1, z1 = rett
        self.pavimento(rett, pavimento[0], pavimento[1:])
        self.stanza(rett, 0, h, muri, ap, t=t, **k)
        self.b(x0, z0, x1, z1, h, h + .5, soffitto)

    def parete(self, x0, z0, x1, z1, h, porte=(), varchi=(), vetrate=(), mat=CARTONGESSO, y=0, telaio=LEGNO_SCURO):
        """Tramezzo. porte = centri (o coppie (k, lato)): luce comoda di 1,7 e anta visiva ripiegata sul muro;
        varchi = (da, a); vetrate = (da, a, sotto, sopra)."""
        porte = [p if isinstance(p, tuple) else (p, 1) for p in porte]
        luci = [(k - .85, k + .85) for k, _ in porte] + list(varchi)
        self.muro(x0, z0, x1, z1, y, y + h, mat, [(a, b, 0, 2.5) for a, b in luci] + list(vetrate))
        lungo_x = x1 - x0 >= z1 - z0
        for a, b in luci:   # architrave e stipiti
            for p, q, q0, q1 in ((a, a + .1, 0, 2.5), (b - .1, b, 0, 2.5), (a + .1, b - .1, 2.4, 2.5)):
                r = (p, z0 - .05, q, z1 + .05) if lungo_x else (x0 - .05, p, x1 + .05, q)
                self.d(*r, y + q0, y + q1, telaio)
        for k, v in porte:
            c = (z1 if lungo_x else x1) + .02 if v > 0 else (z0 if lungo_x else x0) - .08
            r = (k + .9, c, k + 2.4, c + .06) if lungo_x else (c, k + .9, c + .06, k + 2.4)
            self.d(*r, y + .02, y + 2.36, telaio)
        for a, b, q0, q1 in vetrate:
            c = (z0 + z1) / 2 if lungo_x else (x0 + x1) / 2
            r = (a, c - .03, b, c + .03) if lungo_x else (c - .03, a, c + .03, b)
            self.b(*r, y + q0, y + q1, VETRO)

    def falde(self, rett, y, alto, mat=TEGOLE, asse='x', sporge=.4, sotto=LEGNO_SCURO):
        """Tetto a due falde col colmo lungo l'asse indicato, su una soletta di gronda."""
        x0, z0, x1, z1 = rett
        x0, z0, x1, z1 = x0 - sporge, z0 - sporge, x1 + sporge, z1 + sporge
        self.b(x0, z0, x1, z1, y, y + .15, sotto)
        y += .15
        i = .06
        if asse == 'x':
            m = (z0 + z1) / 2
            self.rampa(x0 + i, z0 + i, x1 - i, m, y, y + alto, 'S', mat); self.rampa(x0 + i, m, x1 - i, z1 - i, y, y + alto, 'N', mat)
        else:
            m = (x0 + x1) / 2
            self.rampa(x0 + i, z0 + i, m, z1 - i, y, y + alto, 'E', mat); self.rampa(m, z0 + i, x1 - i, z1 - i, y, y + alto, 'O', mat)

    def pilastri(self, xs, zs, y0, y1, mat, lato=.8, base=None):
        """Griglia di pilastri; base = materiale di plinto e capitello."""
        h = .35 if base else 0
        for z in zs:
            for x in xs:
                l = lato / 2
                self.b(x - l, z - l, x + l, z + l, y0 + h, y1 - h, mat)
                if base:
                    l += .12
                    self.b(x - l, z - l, x + l, z + l, y0, y0 + h, base)
                    self.b(x - l, z - l, x + l, z + l, y1 - h, y1, base)

    def arcata(self, x0, z0, x1, z1, y0, y1, mat, luci, luce_alta, imposta=None):
        """Muro ad archi: luci = [(a, b)]; l'arco e' approssimato da due mensole a gradino, visive."""
        self.muro(x0, z0, x1, z1, y0, y1, mat, [(a, b, 0, luce_alta) for a, b in luci])
        lungo_x = x1 - x0 >= z1 - z0
        for a, b in luci:
            l = b - a
            for largo, g0, g1 in ((.09, .26, .11), (.25, .11, 0)):
                g0, g1 = y0 + luce_alta - l * g0, y0 + luce_alta - l * g1
                for p, q in ((a, a + l * largo), (b - l * largo, b)):
                    if lungo_x: self.d(p, z0, q, z1, g0, g1, mat)
                    else: self.d(x0, p, x1, q, g0, g1, mat)

    # ------------------------------------------------------------ oggetti composti
    def torre(self, cx, cz, lato, piani, mat, porte, tetto=TEGOLE, h=4.3, fascia=PIETRA, solai=ASSI, telaio=None, scale='O'):
        """Torre quadrata con scale interne alternate; porte = per ogni piano, {lato: (larghezza, sotto, sopra)}."""
        r, t = lato / 2, .7
        for i in range(piani):
            y = i * h
            ap = {l: [((cx if l in 'NS' else cz) + d - w / 2, (cx if l in 'NS' else cz) + d + w / 2, a, b)] for l, (w, a, b, d) in porte[i].items()}
            self.stanza((cx - r, cz - r, cx + r, cz + r), y, y + h - .3, mat, ap, t=t, telaio=telaio)
            q = r - t
            if i + 1 < piani:
                # due rampe affiancate dal lato `scale`, alternando il verso
                sx = cx - q + i % 2 * 2 if scale == 'O' else cx + q - 1.8 - i % 2 * 2
                z0, z1 = cz - q + 1.7, cz + q - 1.7
                self.scala(sx, z0, sx + 1.8, z1, y, y + h, 'SN'[i % 2], solai, alzata=.55)
                buco = (sx, z0 + 0.4, sx + 1.8, z1) if i % 2 == 0 else (sx, z0, sx + 1.8, z1 - 0.4)
                self.solaio((cx - r, cz - r, cx + r, cz + r), y + h - .3, y + h, solai, [buco])
        y = piani * h
        self.b(cx - r - .3, cz - r - .3, cx + r + .3, cz + r + .3, y - .3, y + .1, fascia)
        for i in range(3):
            k = r + .1 - i * r / 3
            self.b(cx - k, cz - k, cx + k, cz + k, y + .1 + i * .8, y + .9 + i * .8, tetto)

    def container(self, x, z, verso='x', mat=CONT_BLU, y=0, lungo=6.1):
        """Container da 20 piedi (6,1 x 2,4 x 2,6): x, z = spigolo minimo. verso = asse lungo."""
        w, d = (lungo, 2.44) if verso == 'x' else (2.44, lungo)
        self.b(x, z, x + w, z + d, y, y + 2.6, mat)
        # montanti d'angolo e longheroni, per rompere la scatola
        for px in (x - .04, x + w - .12):
            for pz in (z - .04, z + d - .12):
                self.d(px, pz, px + .16, pz + .16, y + .02, y + 2.58, ACCIAIO)

    def cassa(self, x, z, lato=1.4, y=0, mat=CASSA):
        # mai piu' alta di un salto
        self.b(x - lato / 2, z - lato / 2, x + lato / 2, z + lato / 2, y, y + min(lato, 1.32), mat)

    def vasca(self, rett, y0, y1, mat, t=.4, dentro=None):
        """Bordo di vasca o aiuola con riempimento (materiale, quota)."""
        x0, z0, x1, z1 = rett
        self.stanza(rett, y0, y1, mat, t=t)
        if dentro:
            self.b(x0 + t, z0 + t, x1 - t, z1 - t, y0, dentro[1], dentro[0])


def sottrai(a, t):
    """Rettangolo a meno t, in al massimo 4 pezzi."""
    ax0, az0, ax1, az1 = a
    x0, z0, x1, z1 = max(ax0, t[0]), max(az0, t[1]), min(ax1, t[2]), min(az1, t[3])
    if x0 >= x1 or z0 >= z1:
        return [a]
    out = [(ax0, az0, ax1, z0), (ax0, z1, ax1, az1), (ax0, z0, x0, z1), (x1, z0, ax1, z1)]
    return [(p, q, r, s) for p, q, r, s in out if r - p > 1e-6 and s - q > 1e-6]


# ---------------------------------------------------------------- testo della mappa
def num(v):
    """Numero piu' corto possibile: niente zeri inutili, nemmeno davanti alla virgola."""
    t = f'{v:.2f}'.rstrip('0').rstrip('.')
    t = '0' if t in ('-0', '') else t
    return t.replace('0.', '.', 1) if t.startswith(('0.', '-0.')) else t


def serie(celle):
    """Divide posizioni intere in serie a passo costante: [(inizio, volte, passo)]. Come `serie` in src/objmap.rs."""
    out, celle = [], sorted(celle)
    while celle:
        s, insieme, meglio, passo = celle[0], set(celle), 0, (0, 0, 0)
        for o in celle[1:]:
            by = tuple(o[i] - s[i] for i in range(3))
            run = 1
            while tuple(s[i] + by[i] * (run + 1) for i in range(3)) in insieme:
                run += 1
            if run > meglio:
                meglio, passo = run, by
        out.append((s, meglio, passo))
        via = {tuple(s[i] + passo[i] * j for i in range(3)) for j in range(meglio + 1)}
        celle = [c for c in celle if c not in via]
    return out


def testo(m):
    """Riunisce le serie a passo costante (e le serie di serie) in ripetizioni `x` e scrive la mappa su una riga."""
    gruppi, fissi = {}, []
    for tipo, nome, n in m.el:
        if tipo in 'shamjS':
            fissi.append(' '.join([tipo] + [num(v) for v in n]))
            continue
        gruppi.setdefault((tipo, nome, tuple(n[3:])), []).append(tuple(round(v * 100) for v in n[:3]))
    righe = ['v', f'z {num(m.z)}', f'e {m.ambiente}']
    cento = lambda c: ' '.join(num(v / 100) for v in c)
    for (tipo, nome, resto), celle in gruppi.items():
        assert len(set(celle)) == len(celle), f'{m.nome}: elemento doppio {tipo, nome, resto}'
        file = {}
        for inizio, volte, passo in serie(celle):
            file.setdefault((volte, passo), []).append(inizio)
        for (volte, passo), inizi in file.items():
            for inizio, volte2, passo2 in serie(inizi):
                righe.append(' '.join([tipo] + ([nome] if nome else []) + [cento(inizio)] + [num(v) for v in resto]))
                if volte: righe.append(f'x {volte} {cento(passo)}')
                if volte2: righe.append(f'x {volte2} {cento(passo2)}' + (f' {volte + 1}' if volte else ''))
    return ';'.join(righe + fissi)
