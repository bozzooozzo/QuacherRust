"""Percorsi bhop e surf in stile KZ: si parte, si toccano i punti in ordine, si arriva. Vedi src/course.rs.

Ogni tratto si disegna con la penna `Corsa`, che scrive anche tools/maps/percorsi/<mappa>.txt: la traiettoria usata dalla prova
automatica che percorre la mappa con la fisica del gioco (src/course.rs, `i_percorsi_si_finiscono`).
"""
from pathlib import Path
from kit import *

VERSI = {'E': (1, 0), 'S': (0, 1), 'O': (-1, 0), 'N': (0, -1)}
SCIA = Path(__file__).parent / 'percorsi'


class Corsa:
    """Penna che avanza: `x, z` = centro del bordo davanti dell'ultima pedana, `y` = la sua quota."""
    def __init__(self, m, x, z, y, verso, sostegno):
        self.m, self.x, self.z, self.y, self.v, self.sostegno, self.righe, self.punti = m, x, z, y, verso, sostegno, [], 0

    def _rett(self, avanti, lungo, lato, largo):
        (dx, dz), x, z = VERSI[self.v], self.x, self.z
        a, b = avanti, avanti + lungo
        xs = sorted((x + dx * a - dz * (lato - largo / 2), x + dx * b - dz * (lato + largo / 2)))
        zs = sorted((z + dz * a + dx * (lato - largo / 2), z + dz * b + dx * (lato + largo / 2)))
        return xs[0], zs[0], xs[1], zs[1]

    def pedana(self, vuoto, lungo, largo, mat, lato=0, su=0, spessore=.6, sostegno=True, segna=True):
        """Pedana a `vuoto` metri dal bordo, spostata di `lato` (destra positiva) e di `su`."""
        self.y = r2(self.y + su)
        r = self._rett(vuoto, lungo, lato, largo)
        self.m.b(*r, self.y - spessore, self.y, mat)
        if sostegno: self.sostegno(self, r, self.y - spessore)
        (dx, dz) = VERSI[self.v]
        self.x += dx * (vuoto + lungo) - dz * lato
        self.z += dz * (vuoto + lungo) + dx * lato
        self.x, self.z = r2(self.x), r2(self.z)
        if segna: self.righe.append(f'g {(r[0] + r[2]) / 2:.2f} {self.y:.2f} {(r[1] + r[3]) / 2:.2f} {(r[2] - r[0]) / 2:.2f} {(r[3] - r[1]) / 2:.2f}')
        self.ultima = r
        return r

    def calde(self, quante, vuoto, lungo=2.2, largo=3, lato=0, su=0):
        """Fila di blocchi rossi: ci si passa solo saltando. `lato` alterna destra e sinistra."""
        for i in range(quante): self.pedana(vuoto, lungo, largo, CONT_ROSSO, lato if i % 2 else -lato if i else 0, su, .5)

    def punto(self):
        """Zona di controllo sull'ultima pedana."""
        x0, z0, x1, z1 = self.ultima
        self.m._agg('S', '', x0 + .4, self.y, z0 + .4, x1 - x0 - .8, 3, z1 - z0 - .8)
        if self.punti == 0: self.m.s(((x0 + x1) / 2, (z0 + z1) / 2, self.y))
        self.punti += 1
        self.righe.append('c')

    def gira(self, verso):
        """Cambia direzione sull'ultima pedana."""
        x0, z0, x1, z1 = self.ultima
        dx, dz = VERSI[verso]
        self.v, self.x, self.z = verso, (x0 + x1) / 2 + dx * (x1 - x0) / 2, (z0 + z1) / 2 + dz * (z1 - z0) / 2

    def surf(self, vuoto, lungo, parte, mat, giu=2, largo=6, alto=10):
        """Cresta da surf a due falde. `parte` = -1 si scorre a sinistra della cresta, 1 a destra; la linea di corsa resta dritta."""
        cima = r2(self.y - giu + alto / 2)
        falde = {'E': ('R', 'r'), 'O': ('r', 'R'), 'S': ('q', 'Q'), 'N': ('Q', 'q')}[self.v]   # sinistra, destra della cresta
        c = -parte * largo / 2
        for k, t in ((-1, falde[0]), (1, falde[1])):
            r = self._rett(vuoto, lungo, c + k * largo / 2, largo)
            self.m.b(*r, cima - alto, cima, mat, t)
        r = self._rett(vuoto, lungo, c, largo * 2)
        self.m.b(*r, cima - alto - .5, cima - alto, ACCIAIO)
        self.sostegno(self, r, cima - alto - .5)
        a, b = self._rett(vuoto, .02, c, .02), self._rett(vuoto + lungo, .02, c, .02)
        self.righe.append(f's {(a[0] + a[2]) / 2:.2f} {(a[1] + a[3]) / 2:.2f} {(b[0] + b[2]) / 2:.2f} {(b[1] + b[3]) / 2:.2f} {cima:.2f} {largo} {alto} {parte}')
        (dx, dz) = VERSI[self.v]
        self.x, self.z, self.y = r2(self.x + dx * (vuoto + lungo)), r2(self.z + dz * (vuoto + lungo)), r2(self.y - giu)

    def lancio(self, vuoto, lungo, largo, mat, su, lato=0, sostegno=True):
        """Pedana di salto sull'ultima pedana, che porta al centro della prossima."""
        x0, z0, x1, z1 = self.ultima
        dx, dz = VERSI[self.v]
        da = ((x0 + x1) / 2 + dx * ((x1 - x0) / 2 - 1.4), self.y, (z0 + z1) / 2 + dz * ((z1 - z0) / 2 - 1.4))
        self.righe.append(f'j {da[0]:.2f} {da[1]:.2f} {da[2]:.2f}')
        r = self.pedana(vuoto, lungo, largo, mat, lato, su, sostegno=sostegno)
        self.m.salto(*da, (r[0] + r[2]) / 2, self.y, (r[1] + r[3]) / 2)

    def chiudi(self):
        SCIA.mkdir(exist_ok=True)
        (SCIA / f'{self.m.nome}.txt').write_text('\n'.join(self.righe) + '\n')


# ---------------------------------------------------------------- canyon
def canyon_surf():
    m = Mappa('canyon-surf', 56, 'tramonto')
    # andata lungo la parete nord, ritorno lungo quella sud; in mezzo una cresta di roccia, sotto il letto asciutto del fiume
    F = 100
    m.pavimento((-F - 8, -40, F + 8, 40), TERRA, [(-F - 8, -23, F + 8, -13, SABBIA), (-F - 8, 13, F + 8, 23, SABBIA)], y=0)
    for s in (-1, 1):
        for i in range(9):
            a, h, f = -F - 8 + i * 24, (56, 62, 53, 59, 65, 55, 61, 57)[(i * 3 + (s > 0)) % 8], 31 + (i * 5 + (s > 0) * 2) % 4 * .8
            z0, z1 = sorted((s * f, s * 40)); m.b(a, z0, a + 24, z1, 0, h, ROCCIA)
            z0, z1 = sorted((s * (f - 1.8), s * f)); m.b(a + 3, z0, a + 21, z1, 0, 9 + (i * 7) % 5 * 3, ROCCIA)
            z0, z1 = sorted((s * (f - .9), s * f)); m.b(a + 7, z0, a + 19, z1, 24 + i % 3 * 3, 30 + i % 3 * 3, ROCCIA)
            m.p('albero', a + 8 + i % 3 * 4, s * 36, 0, h); m.p('cespuglio', a + 17, s * 35, 0, h)
    for s in (-1, 1): a, b = sorted((s * (F + 8), s * (F + 14))); m.b(a, -40, b, 40, 0, 58, ROCCIA)
    for i, (a, b, h, w) in enumerate(((-70, -44, 22, 5), (-44, -20, 27, 6), (-20, 8, 20, 5), (8, 34, 25, 6.5), (34, 60, 19, 5))):
        m.b(a, -w, b, w, 0, h, ROCCIA); m.p('albero', (a + b) / 2, 0, i * 60, h); m.b(a + 3, -w - 1.4, b - 5, -w, 0, h * .5, ROCCIA); m.b(a + 5, w, b - 3, w + 1.4, 0, h * .55, ROCCIA)
    for x, z in ((-80, -30), (-52, 28), (-24, -27), (4, 27), (30, -28), (56, 26), (80, -27), (-84, 26), (0, -12), (40, 12)): m.p('albero' if x % 3 else 'cespuglio', x, z); m.b(x + 3, z - 1, x + 5.4, z + 1.2, 0, 1.4, ROCCIA)

    def cavalletto(c, r, y):
        # pali di legno fino a terra, con una traversa
        x0, z0, x1, z1 = r; cx, cz = (x0 + x1) / 2, (z0 + z1) / 2
        if x1 - x0 > 9:
            for x in (x0 + 2, x1 - 2.8): m.b(x, cz - 1.6, x + .8, cz - .8, 0, y, LEGNO_SCURO); m.b(x, cz + .8, x + .8, cz + 1.6, 0, y, LEGNO_SCURO); m.b(x + .1, cz - .8, x + .7, cz + .8, y * .5, y * .5 + .6, LEGNO_SCURO)
        else: m.b(cx - .45, cz - .45, cx + .45, cz + .45, 0, y, LEGNO_SCURO)

    c = Corsa(m, -72, -18, 50, 'E', cavalletto)
    c.pedana(-9, 9, 9, ASSI); c.punto()
    m.ringhiera(-81, -22.4, -81, -13.6, 50, LEGNO_SCURO); m.p('cassa', -79.6, -21, 0, 50); m.p('barile', -79.8, -15, 0, 50); m.p('cartello', -73, -21.6, 'O', 50)
    # 1. riscaldamento: assi larghe, salti facili
    for v, l in ((3.2, 1), (3.4, -2), (3.6, 1.5), (3.8, -1.5), (4, 1)): c.pedana(v, 3, 3, ASSI, l, -.4)
    c.pedana(3.6, 6, 7, ASSI, 0, -.4); c.punto()
    # 2. bhop: nove blocchi rossi a zig zag
    c.calde(9, 3, lato=.9, su=-.2)
    c.pedana(3.2, 7, 8, ASSI, 0, -.4); c.punto()
    # 3. surf: due creste, prima a sinistra poi a destra
    c.surf(3, 22, -1, CEMENTO, giu=4)
    c.surf(4, 22, 1, CEMENTO, giu=4)
    c.pedana(5, 9, 10, ASSI, 0, -3)
    c.punto()
    # traversata del canyon
    c.gira('S')
    for v, l in ((3.6, -1.5), (4.2, 1.5), (4.6, -1)): c.pedana(v, 2.4, 2.4, PIETRA, l, 0, 1)
    c.pedana(4, 9, 9, ASSI, 0, 0); c.punto(); c.gira('O')
    # 4. salti lunghi sui pilastri di pietra
    for v, l in ((4.8, 0), (5.1, 1.5), (5.3, -2), (5.4, 1)): c.pedana(v, 3, 2.6, PIETRA, l, 0, 1.2)
    c.pedana(4.6, 7, 8, ASSI, 0, -.4); c.punto()
    # 5. discesa: gradoni sempre piu' distanti
    for v, l, g in ((5.4, 1.5, -2), (6, -2, -2.5), (6.6, 1.5, -3)): c.pedana(v, 3.4, 3.4, ASSI, l, g)
    c.pedana(5.6, 7, 9, ASSI, 0, -2); c.punto()
    # 6. surf veloce: due creste in discesa
    c.surf(3, 20, 1, ACCIAIO, giu=4)
    c.surf(4.5, 20, -1, ACCIAIO, giu=4.5)
    c.pedana(5, 8, 10, ASSI, 0, -3); c.punto()
    # 7. ultimi blocchi rossi, piu' stretti
    c.calde(5, 3.5, 2, 2.2, .8, -.1)
    c.pedana(3.4, 10, 10, ASSI, 0, -.4); c.punto()
    x0, z0, x1, z1 = c.ultima
    m.ringhiera(x0, z0 + .4, x0, z1 - .4, c.y, LEGNO_SCURO); m.b(x0 + 1, z0 + .6, x0 + 1.6, z0 + 1.2, c.y, c.y + 4, LEGNO_SCURO); m.b(x0 + 1, z1 - 1.2, x0 + 1.6, z1 - .6, c.y, c.y + 4, LEGNO_SCURO); m.b(x0 + 1, z0 + .6, x0 + 1.6, z1 - .6, c.y + 4, c.y + 4.8, GIALLO)
    c.chiudi()
    m.fine = (c.x, c.y)
    m.speciale = True
    return m


# ---------------------------------------------------------------- torre
def torre_surf():
    m = Mappa('torre-surf', 40, 'nuvoloso')
    # silo di cemento da scalare a spirale: si sale attorno al nucleo fino al tetto
    L, A = 24, 56
    m.b(-L - 1, -L - 1, L + 1, L + 1, -1, 0, CEMENTO_SPORCO)
    for y0, y1 in ((0, 20), (20, 38), (38, A)):
        m.stanza((-L - 1, -L - 1, L + 1, L + 1), y0, y1, CEMENTO, {l: [(a, a + 5, 8, 15) for a in (-16, -2.5, 11)] for l in 'NSOE'}, t=1)
    for y in (22, 40, 54): m.stanza((-L, -L, L, L), y, y + 1.2, ACCIAIO, t=.35)
    for s in (-1, 1):
        for y in (5, 24, 42): m.p('lampada_muro', s * 9, -L, 'S', y); m.p('lampada_muro', s * 9, L, 'N', y)
        m.p('container', s * 17, 14 * s, 0); m.p('barile', s * 20, -12); m.p('tubo', -L, s * 8, 'E')

    def mensola(c, r, y):
        # trave dalla pedana alla parete esterna piu' vicina
        x0, z0, x1, z1 = r; cx, cz = (x0 + x1) / 2, (z0 + z1) / 2
        d, l = min((abs(L - cx), 'E'), (abs(-L - cx), 'O'), (abs(L - cz), 'S'), (abs(-L - cz), 'N'))
        if d < .6 or y < 1: return
        if l == 'E': m.b(cx - .25, cz - .25, L, cz + .25, y - .5, y, ACCIAIO)
        if l == 'O': m.b(-L, cz - .25, cx + .25, cz + .25, y - .5, y, ACCIAIO)
        if l == 'S': m.b(cx - .25, cz - .25, cx + .25, L, y - .5, y, ACCIAIO)
        if l == 'N': m.b(cx - .25, -L, cx + .25, cz + .25, y - .5, y, ACCIAIO)

    c = Corsa(m, -12, -15, 1, 'E', mensola)
    c.pedana(-6, 6, 6, LASTRICATO, spessore=1); c.punto()

    def angolo(su, verso):
        """Pedana d'angolo da 6 m con il punto, sempre a 15 m dagli assi: il vuoto si ricava. Poi si gira."""
        (dx, dz) = VERSI[c.v]
        fronte = c.x * dx + c.z * dz
        vuoto = r2(12 - fronte); assert 2 < vuoto < 5.6, (c.v, vuoto)
        # la linea del lato: x o z a 15 m
        linea = {'E': (c.z + 15), 'S': -(c.x - 15), 'O': -(c.z - 15), 'N': (c.x + 15)}[c.v]
        c.pedana(vuoto, 6, 6, CEMENTO, r2(-linea), su, .8); c.punto(); c.gira(verso)

    # lato nord: casse a salire
    for v, l in ((2.4, 0), (2.4, 1), (2.4, -1), (2.4, 0), (2.4, 1)): c.pedana(v, 1.9, 1.9, CASSA, l, 1, 1.9)
    angolo(.8, 'S')
    # lato est: primi blocchi rossi, in piano
    c.calde(4, 3.1, 2.1, 2.6, .5)
    angolo(.4, 'O')
    # lato sud: travi strette
    c.pedana(3.2, 5, 1, ACCIAIO, 0, .6, .4); c.pedana(3.4, 4.4, .9, ACCIAIO, 1.2, .7, .4); c.pedana(3.2, 2, 1, ACCIAIO, -1.2, .8, .4)
    angolo(.8, 'N')
    # lato ovest: su col lancio, poi si scende sulla cresta
    c.lancio(5, 4, 5, LASTRICATO, 8); c.surf(1.5, 9.5, -1, CEMENTO, giu=.5, largo=4, alto=8)
    angolo(-3.5, 'E')
    # secondo giro: salti lunghi
    for v, l, u in ((4.7, 0, .4), (4.9, 1, .5), (4.6, -1, .7)): c.pedana(v, 2, 2.2, PIETRA, l, u, 1)
    angolo(.4, 'S')
    c.calde(4, 3, 2.2, 2.4, .7, .8)
    angolo(.4, 'O')
    # strafe attorno ai pilastri
    for v, l in ((3.2, 3), (3, -4.5), (3, 4.5), (3.2, -3)): c.pedana(v, 2, 2, LASTRICATO, l, .7, .8)
    angolo(.7, 'N')
    c.lancio(11, 8, 6, LASTRICATO, 8)
    angolo(0, 'E')
    # terzo giro: mensole minuscole
    for v, l in ((2.9, 0), (2.9, .8), (2.9, -.8), (2.9, .8), (2.9, -.8)): c.pedana(v, 1.4, 1.4, MARMO, l, .9, .5)
    angolo(.8, 'S')
    # surf lungo prima del finale
    c.surf(2.5, 17.5, 1, ACCIAIO, giu=1.5, largo=4, alto=8)
    angolo(-1.5, 'O')
    c.calde(4, 3.2, 2, 2.2, .8, .6)
    angolo(.4, 'N')
    # l'arrivo e' in cima al nucleo
    c.lancio(7, 10, 10, LASTRICATO, 10, 15, sostegno=False); c.punto()
    cima = c.y - .6
    m.b(-4.6, -4.6, 4.6, 4.6, 0, cima, CEMENTO_SPORCO)
    for y in range(6, int(cima) - 3, 12): m.stanza((-4.9, -4.9, 4.9, 4.9), y, y + 1, GIALLO if y % 24 == 6 else ACCIAIO, t=.3)
    c.chiudi()
    m.speciale = True
    m.fine = (c.x, c.y)
    return m


MAPPE = {f.__name__.replace('_', '-'): f for f in (canyon_surf, torre_surf)}
