"""Mappe sul vuoto e arena di allenamento: la geometria di gioco resta quella collaudata, attorno c'e' il contesto."""
from kit import *


def isola(m, x0, z0, x1, z1, sopra, passi=4):
    """Lembo di terra sospeso: superficie a quota 0 e roccia che si assottiglia sotto."""
    m.b(x0, z0, x1, z1, -1, 0, sopra)
    cx, cz, w, d = (x0 + x1) / 2, (z0 + z1) / 2, (x1 - x0) / 2, (z1 - z0) / 2
    for i in range(passi):
        k = 1.04 - i * .23
        m.b(cx - w * k + i * .3, cz - d * k, cx + w * k + i * .3, cz + d * k, -1 - (i + 1) * 2.2, -1 - i * 2.2, ROCCIA)


def isole_vuoto():
    m = Mappa('isole-vuoto', 40, 'tramonto')
    # cinque isole sospese: tempio al centro, rovine diverse sulle quattro di fuori, booster ai soliti posti
    isola(m, -8, -8, 8, 8, LASTRICATO)
    m.pilastri((-5.5, 5.5), (-1.6, 1.6), 0, 4, MARMO, .8, PIETRA); m.b(-6.2, -2.2, -4.8, 2.2, 4, 4.5, MARMO); m.b(4.8, -2.2, 6.2, 2.2, 4, 4.5, MARMO)
    m.b(-1, -1, 1, 1, 0, 1.1, MARMO); m.b(-.5, -.5, .5, .5, 1.1, 3.4, PIETRA)
    for s in (-1, 1):
        for t in (-1, 1):
            x0, x1 = sorted((s * 22, s * 34)); z0, z1 = sorted((t * 22, t * 34)); isola(m, x0, z0, x1, z1, ERBA if s == t else SABBIA)
            a, b = sorted((s * 32.6, s * 33.4)); c, d = sorted((t * 23, t * 28.4)); m.b(a, c, b, d, 0, 2.6, ARENARIA)
            a, b = sorted((s * 23, s * 28.4)); c, d = sorted((t * 32.6, t * 33.4)); m.b(a, c, b, d, 0, 1.2 if s > 0 else 2.2, ARENARIA)
            m.p('albero' if s == t else 'palma', s * 32.4, t * 32.4); m.p('cespuglio', s * 23.4, t * 30.4); m.p('colonna', s * 33, t * 30.4); m.b(*sorted((s * 25.2, s * 26.4))[:1], *sorted((t * 29.4, t * 30.6))[:1], sorted((s * 25.2, s * 26.4))[1], sorted((t * 29.4, t * 30.6))[1], 0, 1.1, PIETRA)
            m.salto(s * 24, 0, t * 24, s * 3, 0, t * 3); m.salto(s * 7, 0, t * 7, s * 28, 0, t * 28); m.s((s * 30, t * 30))
    # scogli lontani, solo sfondo
    for x, z, y, l in ((-60, 0, -8, 5), (58, -14, 4, 4), (6, -62, 2, 6), (-14, 60, -5, 5), (52, 48, -12, 7), (-50, -56, 8, 4)):
        m.b(x - l, z - l, x + l, z + l, y, y + 1.4, ERBA); m.b(x - l * .8, z - l * .8, x + l * .8, z + l * .8, y - 3, y, ROCCIA); m.b(x - l * .45, z - l * .45, x + l * .5, z + l * .5, y - 6.5, y - 3, ROCCIA); m.p('albero', x, z, 0, y + 1.4)
    m.oggetti(vita=[(0, -5), (0, 5)], scudo=[(-3.4, 0), (3.4, 0)], munizioni=[(6.8, 0), (-6.8, 0), (30, 25), (-30, 25), (30, -25), (-30, -25)])
    m.speciale = True
    return m


def ponte_rotto_vuoto():
    m = Mappa('ponte-rotto-vuoto', 40, 'nuvoloso')
    # viadotto autostradale crollato: due monconi, tre pile superstiti al centro
    for s in (-1, 1):
        def X(a, b): return sorted((s * a, s * b))
        a, b = X(22, 38)
        m.b(a, -10, b, 10, -1, 0, ASFALTO); m.b(a, -9.4, b, 9.4, -2.6, -1, CEMENTO)
        for z in (-9.9, 9.4): m.b(a, z, b, z + .5, 0, 1, CEMENTO)
        m.d(a, -.14, b, .14, 0, .02, BIANCO); m.d(a, -8.6, b, -8.4, 0, .02, BIANCO); m.d(a, 8.4, b, 8.6, 0, .02, BIANCO)
        for x in (26, 34): m.b(s * x - 1, -6, s * x + 1, -3.4, -40, -2.6, CEMENTO); m.b(s * x - 1, 3.4, s * x + 1, 6, -40, -2.6, CEMENTO); m.b(s * x - 1.4, -7.5, s * x + 1.4, 7.5, -4, -2.6, CEMENTO)
        for i in range(8): a2, b2 = X(20.6 + (i % 3) * .4, 22); m.d(a2, -8 + i * 2.2, b2, -7.94 + i * 2.2, -.6, -.54, RUGGINE)
        a, b = X(38, 56); m.b(a, -10, b, 10, -2.6, 0, ASFALTO); m.b(*X(38, 38.5)[:1], -9.4, X(38, 38.5)[1], 9.4, 0, 3, GIALLO); m.b(*X(39, 56)[:1], -9.4, X(39, 56)[1], 9.4, 0, 6, ROCCIA); m.c(*X(38, 39)[:1], -10, X(38, 39)[1], 10, 0, 20)
        m.p('auto', s * 35.4, 3.6 * s, 20); m.p('lampione', s * 36, -9.1, 'S'); m.p('lampione', s * 26, 9.1, 'N'); m.p('new_jersey', s * 33.6, -3.4 * s, 'E'); m.p('cartello', s * 31, -8.8, 'S'); m.p('barile', s * 36.8, -7 * s)
        for z in (-6, 6): t = 1 if z > 0 else -1; m.salto(s * 24, 0, z, s * 2, 0, t * 22); m.salto(s * 4, 0, t * 16, s * 28, 0, t * 4); m.s((s * 32, z))
        m.s((s * 28, 0))
    for z0, z1 in ((-24, -14), (-2, 2), (14, 24)):
        c = (z0 + z1) / 2; m.b(-6, z0, 6, z1, -1, 0, ASFALTO); m.b(-5.4, z0 + .3, 5.4, z1 - .3, -2.4, -1, CEMENTO); m.b(-2, c - 1.4, 2, c + 1.4, -40, -2.4, CEMENTO)
        for i in range(5): m.d(-5 + i * 2.4, z0 - .8, -4.94 + i * 2.4, z0, -.6, -.54, RUGGINE); m.d(-4.2 + i * 2.4, z1, -4.14 + i * 2.4, z1 + .9, -.5, -.44, RUGGINE)
    for t in (-1, 1): z0, z1 = sorted((t * 2, t * 14)); m.b(-1.2, z0, 1.2, z1, -.7, 0, GRIGLIATO)   # travi superstiti: portano alla pila centrale
    for t in (-1, 1): z0, z1 = sorted((t * 23.5, t * 24)); m.b(-5.6, z0, 5.6, z1, 0, 1, CEMENTO); m.p('sacchi_sabbia', 0, t * 19.4, 'S'); m.p('cassa', -5, t * 20.6, 8)
    m.oggetti(vita=[(0, -21), (0, 21)], scudo=[(-3, 0), (3, 0)], munizioni=[(-30, 8), (30, -8), (-26, -8), (26, 8), (0, -16), (0, 16)])
    m.speciale = True
    return m


def _default_practice():
    m = Mappa('_default_practice', 40, 'giorno')
    # poligono di tiro all'aperto: ripari, scala con piattaforma e due rampe da surf in fondo
    m.pavimento((-37.5, -37.5, 37.5, 50), CEMENTO, [(-37.5, -37.5, 37.5, -30, GHIAIA), (-20, -26, 20, 16, ASFALTO)])
    for a, b, c, d, mat in ((-38.5, -37.5, -37.5, 50, CEMENTO), (37.5, -37.5, 38.5, 50, CEMENTO), (-37.5, -38.5, 37.5, -37.5, CEMENTO_SPORCO), (-37.5, 50, 37.5, 51, CEMENTO)): m.b(a, b, c, d, 0, 18.75, mat)
    m.b(-37.5, 28.125, -31.25, 46.875, 0, 6, CEMENTO)
    for x, z in ((-18.125, -13.25), (13.125, -13.25), (-2.5, -.75), (-18.125, 11.75), (13.125, 11.75), (-2.5, -22.625)):
        m.b(x, z, x + 5, z + 1.5, 0, 3, MATTONI); m.d(x - .08, z - .08, x + 5.08, z + 1.58, 3, 3.12, CEMENTO); m.d(x - .06, z - .06, x + 5.06, z + 1.56, 0, .3, CEMENTO_SPORCO)
    for i in range(12): m.b(-37.5 + i * .25, 16.125 + i, -31.25, 17.125 + i, 0, .5 + i * .5, PIETRA)
    m.b(-28.125, 27.8125, 28.125, 34.6875, 0, 6.875, CONT_BLU, 'r'); m.b(-28.125, 37.1875, 28.125, 44.0625, 0, 6.875, CONT_ROSSO, 'r')
    for y, mat, s in ((0, CEMENTO_SPORCO, .1), (5, GIALLO, .05), (18.75, ACCIAIO, .15)):   # zoccolo, fascia e copertina
        h = .5 if y == 0 else .3
        m.d(-37.5, -37.5, 37.5, -37.5 + s, y, y + h, mat); m.d(-37.5, 50 - s, 37.5, 50, y, y + h, mat); m.d(37.5 - s, -37.4, 37.5, 49.9, y, y + h, mat); m.d(-37.5, -37.4, -37.5 + s, 16, y, y + h, mat)
    for x in (-30, -18, -6, 6, 18, 30): m.b(x - .4, -37.5, x + .4, -37, .5, 18, CEMENTO)
    for z in (-28, -10, 8): m.b(37, z - .4, 37.5, z + .4, .5, 18, CEMENTO); m.b(-37.5, z - .4, -37, z + .4, .5, 18, CEMENTO)
    m.tettoia(24, -37, 36.8, -31, 3.4, LAMIERA, ACCIAIO, lati='S'); m.pp('banco_mercato', 'S', (27, -35), (31, -35)); m.pp('scaffale', 'S', (34, -36.8), (-12, -36.8), (-14, -36.8)); m.pp('sacchi_sabbia', 'S', (-26, -33), (-24, -33), (12, -33)); m.pp('cassa', 0, (-35.8, -35.6), (-34.2, -35.8), (35.8, 20)); m.p('cassa', -35.4, -35.6, 10, 1.4); m.pp('barile', 0, (36.4, 18), (36.5, 17), (-36.6, 12)); m.pp('lampione', 0, (-36, -20), (36, -20), (36, 24)); m.p('auto', 34.6, 4, 'N'); m.pp('cassa_militare', 'S', (22, -36.4), (-22, -36.4))
    m.speciale = True
    return m


MAPPE = {f.__name__.replace('_', '-') if f.__name__[0] != '_' else f.__name__: f for f in (isole_vuoto, ponte_rotto_vuoto, _default_practice)}
