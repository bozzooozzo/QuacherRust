"""Arene in citta' e dintorni: bazar, quattro torri, anello, dogana, monastero, acquedotto, bastione."""
from kit import *


def bazar():
    m = Mappa('bazar', 50, 'giorno')
    m.pavimento((-56, -56, 56, 56), SABBIA, [(-8, -46, 8, 46, LASTRICATO), (-46, -8, -8, 8, LASTRICATO), (8, -8, 46, 8, LASTRICATO), (-38, -40, -18, -20, PIASTRELLE), (-40, 15, -20, 37, PIASTRELLE)])
    m.confine(49.5)
    # quinte: case d'arenaria e intonaco di altezze diverse
    m.quinta('N', -56, -30, 46, 9, ARENARIA, piani=2, porta=('S', -42))
    m.quinta('N', -30, -10, 47, 7, BEIGE, piani=2, porta=('S', -22))
    m.quinta('N', -10, 14, 46, 11, ARENARIA, piani=3, porta=('S', 0))
    m.quinta('N', 14, 56, 47, 8, BEIGE, piani=2, porta=('S', 30))
    m.quinta('S', -56, -26, 47, 8, BEIGE, piani=2, porta=('N', -38))
    m.quinta('S', -26, 6, 46, 10, ARENARIA, piani=3, porta=('N', -12))
    m.quinta('S', 6, 32, 47, 7, BIANCO, piani=2, porta=('N', 22))
    m.quinta('S', 32, 56, 46, 9, ARENARIA, piani=2)
    m.quinta('O', -46, -14, 46, 7, BIANCO, piani=2, porta=('E', -34))
    m.quinta('O', -14, 16, 47, 10, ARENARIA, piani=3, porta=('E', 0))
    m.quinta('O', 16, 46, 46, 8, BEIGE, piani=2, porta=('E', 28))
    m.quinta('E', -46, -10, 47, 9, BEIGE, piani=2, porta=('O', -20))
    m.quinta('E', -10, 20, 46, 7, ARENARIA, piani=2, porta=('O', 2))
    m.quinta('E', 20, 46, 47, 10, BIANCO, piani=3, porta=('O', 30))

    # souk coperto: due file di botteghe con il tetto calpestabile, coperte da travi e teli
    for z0, z1 in ((-40, -11), (11, 40)):
        for x0, x1, dentro in ((-13, -7, 'E'), (7, 13, 'O')):
            luci = [(z0 + 1.5 + i * 7, z0 + 5.5 + i * 7, 0, 2.7) for i in range(4)]
            fuori = 'O' if dentro == 'E' else 'E'
            m.stanza((x0, z0, x1, z1), 0, 3.6, BEIGE if (z0 < 0) == (x0 < 0) else ARENARIA,
                     {dentro: luci, fuori: [luci[1], luci[3]], 'N': [], 'S': []})
            for i in range(4):
                m.su_parete('tenda_sole', (x0, z0, x1, z1), dentro, z0 + 3.5 + i * 7, 2.1)
            m.b(x0 + .4, z0 + 13.8, x1 - .4, z0 + 14.1, 0, 3.6, BEIGE)
            m.tetto((x0, z0, x1, z1), 3.6, ARENARIA, parapetto=None)
            for i in range(4):
                m.p('banco_mercato', (x0 + x1) / 2, z0 + 3.5 + i * 7, dentro)
        for i in range(8):
            z = z0 + 1 + i * 3.8
            m.b(-6.7, z, 6.7, z + .25, 5.2, 5.5, LEGNO_SCURO)
        for i in (0, 2, 5):
            m.b(-6.7, z0 + 1.6 + i * 3.8, 6.7, z0 + 4.5 + i * 3.8, 5.5, 5.55, ASSI)
        for x in (-7, 6.7):
            for i in range(8):
                z = z0 + 1 + i * 3.8
                m.b(x, z, x + .3, z + .25, 3.9, 5.5, LEGNO_SCURO)

    # caravanserraglio (nord-est): cortile ad archi, tetto a camminamento
    cx0, cz0, cx1, cz1 = 18, -41, 42, -13
    m.stanza((cx0, cz0, cx1, cz1), 0, 4, ARENARIA, {'O': [(-29, -26, 0, 3)], 'S': [(28, 32, 0, 3.2)], 'E': [(-37, -34.5, 0, 2.6), (-20, -17.5, 0, 2.6)]}, t=.6, telaio=PIETRA)
    m.arcata(22.5, -37, 37.5, -36.5, 0, 4, ARENARIA, [(23.5, 27), (28.25, 31.75), (33, 36.5)], 3.1)
    m.arcata(22.5, -17.5, 37.5, -17, 0, 4, ARENARIA, [(23.5, 27), (28.25, 31.75), (33, 36.5)], 3.1)
    m.arcata(22.5, -36.5, 23, -17.5, 0, 4, ARENARIA, [(-35.5, -31), (-29.5, -24.5), (-23, -18.5)], 3.1)
    m.arcata(37, -36.5, 37.5, -17.5, 0, 4, ARENARIA, [(-35.5, -31), (-29.5, -24.5), (-23, -18.5)], 3.1)
    m.solaio((cx0 - .2, cz0 - .2, cx1 + .2, cz1 + .2), 4, 4.3, LASTRICATO, [(22.8, -36.7, 37.2, -17.3), (38, -34, 40.4, -26)])
    m.scala(38, -34, 40.4, -26, 0, 4.3, 'S', PIETRA, ARENARIA)
    m.stanza((cx0 - .2, cz0 - .2, cx1 + .2, cz1 + .2), 4.3, 5.2, ARENARIA, {'O': [(-23.4, -20.6, 0, .9)], 'S': [(20, 24, 0, .9)]}, t=.3)
    m.vasca((27.5, -29.5, 32.5, -24.5), 0, .7, PIETRA, dentro=(PIASTRELLE, .35))
    m.b(29.6, -27.4, 30.4, -26.6, .35, 1.8, MARMO)
    m.pp('palma', 0, (25, -34.5), (35, -19.5))
    m.pp('vaso_pianta', 0, (24.2, -21), (35.8, -33))

    # casa del mercante (sud-ovest): due piani, patio e scala esterna
    ax0, az0, ax1, az1 = -40, 15, -20, 37
    m.stanza((ax0, az0, ax1, az1), 0, 3.4, BIANCO, {'E': [(20, 22.4, 0, 2.6), (30, 32, 1, 2.4)], 'N': [(-36, -33.6, 0, 2.6), (-28, -26, 1, 2.4)], 'S': [(-30, -27.6, 0, 2.6)], 'O': [(24, 26, 1, 2.4)]}, telaio=LEGNO_SCURO)
    m.muro(-30.2, 15.4, -29.8, 36.6, 0, 3.4, BIANCO, [(18, 20.4, 0, 2.6), (31, 33.4, 0, 2.6)], telaio=LEGNO_SCURO)
    m.solaio((ax0 - .2, az0 - .2, ax1 + .2, az1 + .2), 3.4, 3.7, ASSI, [(-29.5, 24, -21, 26.4)])
    m.scala(-29.5, 24, -21, 26.4, 0, 3.7, 'E', PIETRA, BIANCO)
    m.stanza((ax0, 26.8, -29.8, az1), 3.7, 6.7, BEIGE, {'E': [(29, 31.4, 0, 2.6), (33.5, 35, 1, 2.2)], 'N': [(-36.5, -34.1, 0, 2.6)], 'O': [(31, 33, 1, 2.2)]}, telaio=LEGNO_SCURO)
    m.tetto((ax0, 26.8, -29.8, az1), 6.7, ARENARIA, parapetto=ARENARIA)
    m.stanza((ax0 - .2, az0 - .2, ax1 + .2, az1 + .2), 3.7, 4.6, BIANCO, {'E': [(28, 31, 0, .9)], 'N': [(-34, -30, 0, .9)], 'S': [(ax0 - .2, -29.6, 0, .9)], 'O': [(26.6, az1 + .2 - .3, 0, .9)]}, t=.3)
    m.pp('scaffale', 'E', (-39.2, 19), (-39.2, 22)); m.p('divano', -35, 35.8, 'N'); m.p('scrivania', -33, 24, 'O')
    m.pp('vaso_pianta', 0, (-22, 17), (-24, 35)); m.p('letto', -38.6, 35, 'N', 3.7)
    # ponte fra terrazza e tetti del souk
    m.passerella(-19.8, 28.2, -13.3, 30.8, 3.85, ASSI, 'NS', LEGNO_SCURO)
    m.passerella(13.3, -23.2, 17.8, -20.8, 4.05, ASSI, 'NS', LEGNO_SCURO)
    m.passerella(-6.7, -14.6, 6.7, -12, 3.9, ASSI, 'NS', LEGNO_SCURO)
    m.passerella(-6.7, 12, 6.7, 14.6, 3.9, ASSI, 'NS', LEGNO_SCURO)
    # salite dalla strada ai tetti del souk
    m.scala(-16, -21, -13.5, -13, 0, 3.9, 'N', PIETRA, ARENARIA)
    m.b(-16, -23.6, -13.5, -21, 0, 3.9, ARENARIA)
    m.scala(13.5, 13, 16, 21, 0, 3.9, 'S', PIETRA, ARENARIA)
    m.b(13.5, 21, 16, 23.6, 0, 3.9, ARENARIA)

    # piazza della fontana (nord-ovest)
    m.vasca((-31.5, -33.5, -24.5, -26.5), 0, .8, MARMO, .5, (PIASTRELLE, .4))
    m.b(-28.7, -30.7, -27.3, -29.3, .4, 2.2, MARMO); m.b(-29.3, -31.3, -26.7, -28.7, 2.2, 2.45, MARMO)
    m.pp('palma', 0, (-38, -40), (-18, -40), (-38, -20), (-18, -20))
    m.pp('panchina', 'S', (-28, -37.5)); m.pp('panchina', 'N', (-28, -22.5))
    m.palazzo((-44, -17, -32, -11), 4.6, ARENARIA, finestre='SN', porta=('S', -36))
    m.tettoia(-31, -16, -20, -11, 3.1, ASSI, LEGNO_SCURO)
    m.pp('banco_mercato', 'S', (-28.5, -14), (-24.5, -14)); m.p('banco_mercato', -21.5, -13.5, 'E')

    # mercato aperto e minareto (sud-est)
    m.palazzo((30, 27, 36, 33), 16, ARENARIA, fascia=PIETRA, finestre='NESO', piani=3, passo=2.2)
    m.b(30.8, 27.8, 35.2, 32.2, 16, 19, BIANCO); m.b(30.3, 27.3, 35.7, 32.7, 19, 19.4, PIETRA); m.b(31.8, 28.8, 34.2, 31.2, 19.4, 21.4, TEGOLE)
    for x, z in ((21, 14), (30, 15), (38, 22), (22, 27), (24, 38), (36, 39)):
        m.b(x - 2.2, z - 1.8, x + 2.2, z + 1.8, 2.7, 2.78, [ASSI, LAMIERA][(x + z) % 2])
        for dx in (-2, 2):
            for dz in (-1.6, 1.6):
                m.b(x + dx - .06, z + dz - .06, x + dx + .06, z + dz + .06, 0, 2.7, LEGNO_SCURO)
        m.p('banco_mercato', x, z, 'S' if z > 20 else 'N')
    m.pp('cassa', 0, (40, 13), (41.6, 13.3), (20, 34), (-43, 12), (-17, 41)); m.p('cassa', 40.6, 13, 20, 1.4)
    m.palazzo((40, 34, 47, 42), 5, BEIGE, finestre='ON', porta=('O', 38))

    # strada centrale: ripari
    m.p('furgone', -30, -3, 80); m.p('auto', 27, 4, 95); m.pp('cassa', 0, (-14, 5), (13, -6)); m.pp('barile', 0, (-15.4, 6), (14.2, -7))
    m.vasca((-3, -3, 3, 3), 0, 1.1, PIETRA, dentro=(TERRA, .9)); m.p("palma", 0, 0, 0, .9)
    m.pp('cassonetto', 'E', (-44.8, 20)); m.pp('lampione', 0, (-20, 8.5), (20, -8.5), (40, 9))
    m.auto = 12
    m.oggetti(vita=[(0, -26), (0, 26), (-28, -24.5)], scudo=[(30, -31, 0), (-35, 32, 3.7)],
              munizioni=[(-40, -30), (-24, 40), (26, 10), (40, -4), (-10, 20, 3.9), (10, -30, 3.9), (20, -20, 4.3), (-24, 0), (32, 36), (-16, -35)])
    return m


def quattro_torri():
    m = Mappa('quattro-torri', 50, 'tramonto')
    m.pavimento((-56, -56, 56, 56), LASTRICATO, [(-15, -15, 15, 15, PIASTRELLE), (-46, 38, -20, 46, ERBA), (20, -46, 46, -38, ERBA)])
    m.confine(48.5)
    m.quinta('N', -56, -22, 46, 9, PIETRA, piani=2, porta=('S', -34))
    m.quinta('N', -22, 4, 47, 7, BEIGE, piani=2, porta=('S', -8))
    m.quinta('N', 4, 56, 46, 10, MATTONI, piani=2, porta=('S', 14))
    m.quinta('S', -56, -6, 46, 8, BEIGE, piani=2, porta=('N', -14))
    m.quinta('S', -6, 26, 47, 11, PIETRA, piani=3, porta=('N', 8))
    m.quinta('S', 26, 56, 46, 8, MATTONI, piani=2, porta=('N', 36))
    m.quinta('O', -46, -8, 47, 10, BEIGE, piani=2, porta=('E', -16))
    m.quinta('O', -8, 46, 46, 8, PIETRA, piani=2, porta=('E', 8))
    m.quinta('E', -46, 10, 46, 9, PIETRA, piani=2, porta=('O', -8))
    m.quinta('E', 10, 46, 47, 7, BEIGE, piani=2, porta=('O', 18))
    # quattro torri di pietre diverse, unite da un camminamento ad archi
    P, F = (2, 0, 2.7, 0), (1.2, 1.1, 2.4, 0)
    for sx, sz, mat, piani in ((-1, -1, PIETRA, 4), (1, -1, MATTONI, 3), (-1, 1, ARENARIA, 3), (1, 1, PIETRA, 4)):
        dx, dz = 'E' if sx < 0 else 'O', 'S' if sz < 0 else 'N'
        fx, fz = 'O' if sx < 0 else 'E', 'N' if sz < 0 else 'S'
        base = {dx: P, dz: P}
        m.torre(sx * 28, sz * 28, 10, piani, mat, [base, {dx: P, dz: P, fx: F}] + [{dx: F, dz: F, fx: F, fz: F}] * (piani - 2), scale=fx)
    for sz in (-1, 1):
        z = sz * 28
        m.arcata(-23, z - 1.5, 23, z + 1.5, 0, 4, PIETRA, [(-21, -16), (-14.5, -9.5), (-4, 4), (9.5, 14.5), (16, 21)], 3.2)
        m.b(-23, z - 1.7, 23, z + 1.7, 4, 4.3, LASTRICATO)
        m.muro(-23, z - 1.7, 23, z - 1.45, 4.3, 5.2, PIETRA, [(-8, -5, 0, .9)] if sz > 0 else [])
        m.muro(-23, z + 1.45, 23, z + 1.7, 4.3, 5.2, PIETRA, [(5, 8, 0, .9)] if sz < 0 else [])
    m.scala(5, -26.3, 8, -18.5, 0, 4.3, 'N', PIETRA, PIETRA)
    m.scala(-8, 18.5, -5, 26.3, 0, 4.3, 'S', PIETRA, PIETRA)
    for sx in (-1, 1):
        x = sx * 28
        m.b(x - 1.5, -23, x + 1.5, 23, 4, 4.3, ASSI)
        m.ringhiere((x - 1.5, -23, x + 1.5, -1.6), 4.3, 'OE', LEGNO_SCURO); m.ringhiere((x - 1.5, 1.6, x + 1.5, 23), 4.3, 'OE', LEGNO_SCURO)
        for z in (-14, -7, 7, 14): m.b(x - .25, z - .25, x + .25, z + .25, 0, 4, LEGNO_SCURO)
    # case a ridosso dei ponti di legno: dal tetto si passa sul ponte
    for sx, mat in ((-1, BEIGE), (1, MATTONI)):
        a, b = sorted((sx * 29.5, sx * 40))
        fuori, dentro = ('O', 'E') if sx < 0 else ('E', 'O')
        m.stanza((a, -6, b, 6), 0, 4, mat, {'N': [(sx * 34 - 1.1, sx * 34 + 1.1, 0, 2.6)], 'S': [(sx * 36 - 1.1, sx * 36 + 1.1, 0, 2.6)], dentro: [(-1.2, 1.2, 0, 2.6)], fuori: [(-3, -1, 1, 2.5), (1, 3, 1, 2.5)]}, telaio=LEGNO_SCURO)
        m.tetto((a, -6, b, 6), 4, TEGOLE, sporge=0)
        m.p('scrivania', sx * 34, 0, fuori); m.p('scaffale', sx * 31.2, -5.2, 'S'); m.p('letto', sx * 38, 4, 'N')
        m.pp('vaso_pianta', 0, (sx * 37, -7), (sx * 31.5, 7))
    # loggia centrale: tetto raggiungibile, pozzo sotto
    m.b(-8, -8, 8, 8, 0, .4, MARMO)
    m.pilastri((-6.5, 0, 6.5), (-6.5, 6.5), .4, 4, PIETRA, .9, MARMO); m.pilastri((-6.5, 6.5), (0,), .4, 4, PIETRA, .9, MARMO)
    m.solaio((-8, -8, 8, 8), 4, 4.4, MARMO, [(-2.5, -2.5, 2.5, 2.5)])
    m.stanza((-2.8, -2.8, 2.8, 2.8), 4.4, 5, MARMO, t=.3)
    m.vasca((-1.6, -1.6, 1.6, 1.6), .4, 1.3, PIETRA, dentro=(PIASTRELLE, .9))
    m.scala(-15.5, -1.5, -8, 1.5, 0, 4.4, 'E', PIETRA, PIETRA)
    m.scala(8, -1.5, 15.5, 1.5, 0, 4.4, 'O', PIETRA, PIETRA)
    # ripari e arredi della piazza
    for x, z in ((-13, -13), (13, 13), (13, -13), (-13, 13)):
        m.vasca((x - 1.8, z - 1.8, x + 1.8, z + 1.8), 0, .9, PIETRA, dentro=(TERRA, .75)); m.p('albero', x, z, 0, .75)
    m.pp('panchina', 'N', (0, -14), (4, -14)); m.pp('panchina', 'S', (0, 14), (-4, 14))
    m.pp('banco_mercato', 'S', (-12, -38), (-6, -38), (0, -38)); m.pp('banco_mercato', 'N', (12, 38), (6, 38), (0, 38))
    m.pp('cassa', 0, (-20, -18), (20, 18), (-41, -20), (41, 20), (-18, 40), (18, -40)); m.pp('barile', 0, (-20.2, -19.6), (20.3, 19.6), (40, 21.4))
    m.pp('lampione', 0, (-17, -6), (17, 6), (-6, 33), (6, -33)); m.p('auto', -40, -38, 20); m.p('furgone', 39, 38, 200)
    m.pp('albero', 0, (-40, 42), (-28, 41.5), (28, -42), (40, -42)); m.pp('panchina', 'N', (-34, 37)); m.pp('cassa', 0, (12, 0), (-12, 5))
    m.auto = 12
    m.oggetti(vita=[(0, -4.5, .4), (-34, 3), (34, -3)], scudo=[(-26, 28, 8.6), (26, -28, 8.6)],
              munizioni=[(-28, -26.5, 0), (28, 26.5, 0), (0, -28, 4.3), (0, 28, 4.3), (-28, 0, 4.3), (28, 0, 4.3), (-40, 12), (40, -12), (5, 5, 4.4), (-20, 0)])
    return m


def anello():
    m = Mappa('anello', 50, 'tramonto')
    # strada ad anello con marciapiedi, attorno a un isolato con galleria e giardino
    m.pavimento((-56, -56, 56, 56), LASTRICATO, [(-40, -40, 40, 40, ASFALTO), (-28, -28, 28, 28, LASTRICATO), (-16, -16, 16, 16, ERBA), (-16, -2, 16, 2, GHIAIA), (-2, -16, 2, -2, GHIAIA), (-2, 2, 2, 16, GHIAIA)])
    m.confine(48.5)
    alt = ((-56, -34, 46, 9, MATTONI, 2), (-34, -8, 47, 12, BEIGE, 3), (-8, 20, 46, 8, BIANCO, 2), (20, 56, 47, 10, AZZURRO, 2))
    for i, (a, b, f, h, mat, n) in enumerate(alt):
        m.quinta('N', a, b, f, h, mat, piani=n, porta=('S', max(a, -40) + 6))
        m.quinta('S', -b, -a, f, h, [BEIGE, MATTONI, VERDE, BIANCO][i], piani=n, porta=('N', -max(a, -40) - 6))
    for a, b, f, h, mat, n in ((-46, -16, 47, 9, VERDE, 2), (-16, 12, 46, 13, MATTONI, 3), (12, 46, 47, 8, BEIGE, 2)):
        m.quinta('O', a, b, f, h, mat, piani=n, porta=('E', a + 8)); m.quinta('E', -b, -a, f, h, mat, piani=n, porta=('O', -a - 8))
    # isolato: quattro corpi a portico con tetto calpestabile, separati dai passaggi
    R, Q = 27, 18
    for x0, z0, x1, z1, asse in ((-R, -R, -3.5, -Q, 'x'), (3.5, -R, R, -Q, 'x'), (-R, Q, -3.5, R, 'x'), (3.5, Q, R, R, 'x'),
                                 (-R, -Q + 3, -Q, -3.5, 'z'), (-R, 3.5, -Q, Q - 3, 'z'), (Q, -Q + 3, R, -3.5, 'z'), (Q, 3.5, R, Q - 3, 'z')):
        fuori = ('N' if z0 < 0 else 'S') if asse == 'x' else ('O' if x0 < 0 else 'E')
        dentro = {'N': 'S', 'S': 'N', 'O': 'E', 'E': 'O'}[fuori]
        a, b = (x0, x1) if asse == 'x' else (z0, z1)
        mz = (a + b) / 2
        w = (b - a) / 2 - 3
        ap = {fuori: [(mz - w, mz - w + 2.4, 0, 2.7), (mz + w - 2.4, mz + w, .9, 2.6)], dentro: [(mz - w, mz - w + 3, 0, 2.9), (mz + w - 3, mz + w, 0, 2.9)] if w > 4 else [(mz - 1.5, mz + 1.5, 0, 2.9)]}
        lati = 'OE' if asse == 'x' else 'NS'
        for l in lati: ap[l] = [((z0 + z1) / 2 - 1.2, (z0 + z1) / 2 + 1.2, 0, 2.7) if asse == 'x' else ((x0 + x1) / 2 - 1.2, (x0 + x1) / 2 + 1.2, 0, 2.7)]
        m.stanza((x0, z0, x1, z1), 0, 4, MATTONI if asse == 'x' else BEIGE, ap)
    m.solaio((-R - .3, -R - .3, R + .3, R + .3), 4, 4.3, CEMENTO, [(-Q + .5, -Q + .5, Q - .5, Q - .5), (-26, -17, -23.6, -9), (23.6, 9, 26, 17), (-3, -R - .3, 3, -R + 2)])
    m.scala(-26, -17, -23.6, -9, 0, 4.3, 'N', CEMENTO)
    m.scala(23.6, 9, 26, 17, 0, 4.3, 'S', CEMENTO)
    m.stanza((-R - .3, -R - .3, R + .3, R + .3), 4.3, 5.2, CEMENTO, {'N': [(-3, 3, 0, .9), (-20, -16, 0, .9)], 'S': [(16, 20, 0, .9)], 'O': [(8, 12, 0, .9)], 'E': [(-12, -8, 0, .9)]}, t=.25)
    for a, b in ((-Q + .5, -1.4), (1.4, Q - .5)):
        m.ringhiere((-Q + .5, a, Q - .5, b), 4.3, 'OE')
    # marciapiedi rialzati e cordoli dell'isolato
    for r in ((-46.9, -46.9, 46.9, -40.5), (-46.9, 40.5, 46.9, 46.9), (-46.9, -40.5, -40.5, 40.5), (40.5, -40.5, 46.9, 40.5)):
        m.b(*r, 0, .15, LASTRICATO)
    for r in ((-40.5, -40.5, 40.5, -40.2), (-40.5, 40.2, 40.5, 40.5), (-40.5, -40.2, -40.2, 40.2), (40.2, -40.2, 40.5, 40.2)):
        m.b(*r, 0, .18, PIETRA)
    m.stanza((-28.6, -28.6, 28.6, 28.6), 0, .15, PIETRA, {'N': [(-3, 3, 0, .15)], 'S': [(-3, 3, 0, .15)], 'O': [(-3, 3, 0, .15)], 'E': [(-3, 3, 0, .15)]})
    # lesene e cornice di gronda sui fronti dell'isolato
    for i in range(5):
        for s in (-1, 1):
            k = 4.4 + i * 5.5
            for q in (-R - .12, R - .05): m.d(s * k - .3, q, s * k + .3, q + .17, 0, 4, PIETRA)
    # chioschi e pensiline sui marciapiedi
    m.tettoia(-24, -46, -14, -43.2, 2.8, LAMIERA); m.tettoia(14, 43.2, 24, 46, 2.8, LAMIERA)
    m.pp('panchina', 'S', (-21, -45.3), (-17, -45.3), y=.15); m.pp('panchina', 'N', (21, 45.3), (17, 45.3), y=.15)
    m.palazzo((-45, 26, -42.4, 30), 3, VERDE, finestre='E'); m.palazzo((42.4, -30, 45, -26), 3, VERDE, finestre='O')
    # padiglione al centro del giardino, collegato al tetto da due passerelle
    m.b(-6, -6, 6, 6, 0, .5, PIETRA)
    m.pilastri((-5, 5), (-5, 5), .5, 4, MARMO, .9, PIETRA)
    m.b(-6.3, -6.3, 6.3, 6.3, 4, 4.3, CEMENTO)
    m.b(-2, -2, 2, 2, .5, 4, PIETRA); m.b(-2, -2, 2, 2, 4.3, 9, PIETRA); m.b(-2.4, -2.4, 2.4, 2.4, 9, 9.4, MARMO); m.b(-1, -1, 1, 1, 9.4, 12, MARMO)
    m.passerella(-17.5, -1.3, -6.3, 1.3, 4.3, GRIGLIATO, 'NS'); m.passerella(6.3, -1.3, 17.5, 1.3, 4.3, GRIGLIATO, 'NS')
    m.scala(3.3, 6.3, 6, 14, 0, 4.3, 'N', PIETRA, PIETRA); m.scala(-6, -14, -3.3, -6.3, 0, 4.3, 'S', PIETRA, PIETRA)
    for x, z in ((-11, -9), (11, 9), (11, -9), (-11, 9)):
        m.b(x - 3, z - .5, x + 3, z + .5, 0, 1.2, PIETRA); m.p('albero', x, z - 3, x * 9); m.p('cespuglio', x - 2, z + 1.4); m.p('cespuglio', x + 1.6, z + 1.5)
    m.pp('panchina', 'S', (-10, 3), (10, 3)); m.pp('panchina', 'N', (-10, -3), (10, -3))
    # strada: auto in sosta, bus-stop, isole
    m.pp('auto', 'E', (-20, -38.6), (-12, -38.6), (12, 38.6), (30, 38.6)); m.pp('auto', 'N', (-38.6, 14), (38.6, -14), (38.6, 24)); m.p('furgone', 24, -38.4, 90); m.p('furgone', -38.4, -20, 0)
    m.pp('new_jersey', 'S', (-34, 0), (34, 0), (-31.8, 0), (31.8, 0)); m.pp('new_jersey', 'E', (0, -33), (0, 33))
    for k in (-33, -11, 11, 33):
        m.pp('lampione', 0, (k, -41), (k, 41))
    m.d(-40, -34.1, 40, -33.9, 0, .02, GIALLO); m.d(-40, 33.9, 40, 34.1, 0, .02, GIALLO)
    m.pp('cassonetto', 'S', (-30, -44), (6, -44)); m.pp('cassonetto', 'N', (30, 44)); m.pp('cassa', 0, (-24, 22), (24, -22), (-12, 24)); m.pp('scaffale', 'E', (-26.3, 6), (-26.3, 9)); m.pp('banco_mercato', 'S', (-10, -20), (10, -20), (12, 24.5))
    m.auto = 12
    m.oggetti(vita=[(0, -5, .5), (-22, 8), (22, -8)], scudo=[(0, 5, 4.3), (0, -36)],
              munizioni=[(-15, -22), (15, 22), (-22, 22, 4.3), (22, -22, 4.3), (-36, 34), (36, -34), (-43, 0, .15), (43, 0, .15), (0, 43, .15), (0, 14)])
    return m


def dogana():
    m = Mappa('dogana', 52, 'nuvoloso')
    # valico: autostrada nord-sud sotto una grande pensilina, uffici a est, capannone ispezioni a ovest
    m.pavimento((-56, -56, 56, 56), CEMENTO, [(-13, -56, 13, 56, ASFALTO), (-46, 16, -18, 46, ASFALTO), (18, -46, 46, -18, GHIAIA), (-46, -46, -30, -34, ERBA)])
    m.confine(50.5)
    m.quinta('N', -56, -13, 48, 6, CEMENTO, piani=1, fascia=ACCIAIO); m.quinta('N', 13, 56, 47, 8, LAMIERA, luci=False)
    m.quinta('S', -56, -13, 47, 9, LAMIERA, luci=False); m.quinta('S', 13, 56, 48, 7, CEMENTO, piani=2)
    m.quinta('O', -48, -10, 48, 7, BIANCO, piani=2, porta=('E', -30, ACCIAIO)); m.quinta('O', -10, 47, 47, 10, LAMIERA, luci=False)
    m.quinta('E', -47, 14, 48, 9, BIANCO, piani=2, porta=('O', 0, ACCIAIO)); m.quinta('E', 14, 48, 47, 6, MATTONI, piani=1)
    for s in (-1, 1):   # portali chiusi della strada
        a, b = sorted((s * 48.5, s * 56))
        m.b(-13, a, 13, b, 0, 1.1, CEMENTO_SPORCO); m.b(-13, a + (.6 if s > 0 else 6.1), 13, b - (6.1 if s > 0 else .6), 1.1, 7, LAMIERA)
        m.b(-13.5, a, -12.3, b, 1.1, 8, CEMENTO); m.b(12.3, a, 13.5, b, 1.1, 8, CEMENTO); m.b(-12.3, a, 12.3, b, 7, 8.2, GIALLO)
    # pensilina con tetto praticabile
    m.b(-17, -9, 17, 9, 6, 6.6, BIANCO); m.b(-17.3, -9.3, 17.3, -9, 5.8, 7, AZZURRO); m.b(-17.3, 9, 17.3, 9.3, 5.8, 7, AZZURRO)
    m.pilastri((-14, -4.7, 4.7, 14), (-6, 6), 0, 6, CEMENTO, .8, GIALLO)
    # corsie: isole spartitraffico, garitte, sbarre
    for x in (-9.3, 0, 9.3):
        m.b(x - 1.4, -10, x + 1.4, 10, 0, .2, CEMENTO_SPORCO)
        m.b(x - 1.4, -10.6, x + 1.4, -10, 0, 1.1, GIALLO); m.b(x - 1.4, 10, x + 1.4, 10.6, 0, 1.1, GIALLO)
        m.stanza((x - 1.2, -2.4, x + 1.2, 2.4), .2, 1.2, ACCIAIO, {'N': [(x - .7, x + .7, 0, 1)], 'S': [(x - .7, x + .7, 0, 1)]}, t=.15)
        m.pilastri((x - 1.1, x + 1.1), (-2.3, 2.3), 1.2, 2.8, ACCIAIO, .2); m.b(x - 1.5, -2.7, x + 1.5, 2.7, 2.8, 3, BIANCO)
    for x, z in ((-7.9, -4.3), (1.4, -4.3), (1.4, 4.3), (-7.9, 4.3)):
        m.b(x, z - .05, x + 5, z + .05, 1, 1.15, CONT_ROSSO)
    for z in (-34, -22, 22, 34):
        for x in (-6.5, 6.5): m.d(x - .1, z - 3, x + .1, z + 3, 0, .02, BIANCO)
    # capannone ispezioni (ovest): due portoni, soppalco con ufficio
    m.stanza((-44, -14, -20, 12), 0, 6, LAMIERA, {'E': [(-10, -4.5, 0, 4.5), (-1.3, 1.3, 3.8, 6), (2, 7.5, 0, 4.5)], 'O': [(-3, 0, 0, 3)], 'N': [(-36, -33, 0, 3), (-28, -24, 3.6, 5)], 'S': [(-30, -26, 0, 3.4), (-42, -38, 4.6, 5.6)]}, t=.3)
    m.tetto((-44, -14, -20, 12), 6, CEMENTO, sporge=.3)
    m.solaio((-43.7, -13.7, -36, 11.7), 3.5, 3.8, GRIGLIATO, [(-43.7, 1, -41.3, 8)]); m.scala(-43.7, 1, -41.3, 8, 0, 3.8, 'N', GRIGLIATO)
    m.ringhiere((-43.7, -13.7, -36, -1.4), 3.8, 'E'); m.ringhiere((-43.7, 1.4, -36, 11.7), 3.8, 'E')
    m.pilastri((-36.2,), (-13, -5, 3, 11), 0, 3.5, ACCIAIO, .3)
    m.p('furgone', -27, -7.5, 90); m.pp('bancale', 'S', (-32, 6), (-32, 8), (-24, 9)); m.pp('cassa', 0, (-32, 8), (-24, 9), y=.15); m.p('cassa', -34, -12.5)
    m.pp('scaffale', 'E', (-43, -10), (-43, -7.5), y=3.8); m.p('scrivania', -39, -11.5, 'S', 3.8); m.pp('scaffale', 'S', (-30, -13.2), (-22.6, -13.2))
    # palazzina uffici (est): due piani, ponte vetrato sopra la strada fino al soppalco
    U = (20, -12, 42, 14)
    m.stanza(U, 0, 3.5, BIANCO, {'O': [(-1.5, 1.5, 0, 2.7), (5, 9, 1, 2.6), (-9, -5, 1, 2.6)], 'S': [(28, 30, 0, 2.6), (35, 38, 1, 2.6)], 'N': [(24, 26, 0, 2.6), (32, 36, 1, 2.6)], 'E': [(8, 10, 0, 2.6)]}, telaio=ACCIAIO)
    m.muro(20.4, -4.2, 41.6, -4, 0, 3.5, CARTONGESSO, [(22, 24, 0, 2.6), (36, 38, 0, 2.6)]); m.muro(20.4, 4.6, 41.6, 4.8, 0, 3.5, CARTONGESSO, [(29, 31, 0, 2.6)])
    m.solaio(U, 3.5, 3.8, PIASTRELLE, [(33, 5.8, 40.5, 8.2)]); m.scala(33, 5.8, 40.5, 8.2, 0, 3.8, 'O', CEMENTO)
    m.stanza(U, 3.8, 7.2, BIANCO, {'O': [(-1.4, 1.4, 0, 2.6), (5, 11, .9, 2.4), (-10, -4, .9, 2.4)], 'S': [(24, 27, .9, 2.4), (34, 38, .9, 2.4)], 'N': [(24, 26, 0, 2.6), (32, 36, .9, 2.4)], 'E': [(-8, -5, .9, 2.4)]}, telaio=ACCIAIO)
    m.muro(29, -11.6, 29.2, 13.6, 3.8, 7.2, CARTONGESSO, [(-8, -6, 0, 2.6), (-1, 1, 0, 2.6), (9, 11, 0, 2.6)])
    m.tetto(U, 7.2, CEMENTO)
    m.scala(23.8, -20, 26.2, -13.2, 0, 3.8, 'S', GRIGLIATO); m.b(23.8, -13.2, 26.2, -12, 3.5, 3.8, GRIGLIATO)
    # passerella pedonale sotto la pensilina, dagli uffici al soppalco del capannone
    m.passerella(-20, -1.3, 20, 1.3, 3.8, GRIGLIATO, 'NS', ACCIAIO, [(-17, -1.1), (-17, 1.1), (17, -1.1), (17, 1.1)])
    m.passerella(-36, -1.3, -20.4, 1.3, 3.8, GRIGLIATO, 'NS', ACCIAIO, [(-28, -1.1), (-28, 1.1)])
    m.pp('scrivania', 'S', (24, 10), (28, 10), (24, -8)); m.pp('sedia', 'N', (24, 11), (28, 11), (24, -7)); m.pp('armadietto', 'N', (35, 13.3), (36, 13.3), (37, 13.3)); m.p('panchina', 33, -3.4, 'S'); m.p('quadro_elettrico', 41.5, 0, 'O', 1)
    m.pp('scrivania', 'S', (23, 8), (25.6, 8), (33, -9), (36, -9), y=3.8); m.pp('server', 'O', (40.8, 11), (40.8, 12.2), y=3.8); m.p('divano', 21.2, -7, 'E', 3.8)
    # piazzale container (nord-est): blocchi sfalsati con una catasta scalabile
    for x, z, v, mat, y in ((20, -40, 'x', CONT_BLU, 0), (20, -40, 'x', CONT_ROSSO, 2.6), (28, -45, 'z', RUGGINE, 0), (33, -36, 'x', CONT_ROSSO, 0), (33, -33.4, 'x', CONT_BLU, 0), (41, -44, 'z', CONT_BLU, 0), (20, -28, 'z', CONT_ROSSO, 0), (36, -25, 'x', RUGGINE, 0), (30, -28, 'z', CONT_BLU, 0)):
        m.container(x, z, v, mat, y)
    m.cassa(27.6, -35.4, 1.3); m.cassa(29, -35.4, 1.3); m.cassa(29, -34, 1.3); m.cassa(18.8, -36.4, 1.3)
    m.pp('barile', 0, (24, -30), (24.8, -30.3), (40, -30)); m.p('traliccio', 44.5, -22)
    # parcheggio camion (sud-ovest), giardinetto e sosta (nord-ovest), area sud-est
    for x in (-42, -36, -30, -24): m.d(x - .08, 32, x + .08, 42, 0, .02, BIANCO)
    m.p('furgone', -39, 37, 180); m.p('furgone', -27, 36.5, 180); m.container(-34.2, 32.6, 'z', CONT_ROSSO, .9); m.b(-34.3, 32.4, -31.7, 40.5, .5, .9, ACCIAIO)
    for z in (33.2, 37.6, 38.8): m.b(-34.1, z, -31.9, z + .9, 0, .5, GOMMA)
    m.palazzo((-43, 20, -33, 26), 4, MATTONI, finestre='SE', porta=('S', -36)); m.scala(-32.75, 21, -25.75, 23.4, 0, 4, 'O', GRIGLIATO, CEMENTO_SPORCO)
    m.palazzo((-40, -30, -30, -22), 3.6, BIANCO, finestre='NE', porta=('E', -26)); m.scala(-29.75, -24.4, -22.75, -22, 0, 3.6, 'O', CEMENTO, CEMENTO)
    m.pp('albero', 0, (-43, -43), (-36, -39), (-44, -36)); m.pp('panchina', 'S', (-39, -43)); m.pp('auto', 'S', (-26, -40), (-22, -40), (-18, -40))
    m.palazzo((22, 26, 34, 34), 4, LAMIERA, finestre='NO', porta=('N', 31, ACCIAIO)); m.scala(34.25, 27, 41.25, 29.4, 0, 4, 'O', GRIGLIATO, CEMENTO_SPORCO)
    m.tettoia(20, 38, 36, 44, 3.4, LAMIERA); m.pp('auto', 'N', (23, 41), (28, 41), (33, 41)); m.pp('cassonetto', 'O', (45.8, 30), (45.8, 33))
    m.pp('new_jersey', 'S', (-6, -16), (6, 16), (-3.8, -16), (3.8, 16), (-6, 38), (6, -38)); m.pp('new_jersey', 'E', (-14.5, -26), (-14.5, 26), (14.5, 26), (14.5, -26), (-14.5, -28.2), (14.5, 28.2))
    m.pp('lampione', 0, (-15.5, -34), (15.5, -34), (-15.5, 34), (15.5, 34)); m.pp('cartello', 'N', (-14, -13)); m.pp('cartello', 'S', (14, 13)); m.pp('bidone', 0, (-18.8, -3), (18.8, 3))
    m.auto = 12
    m.oggetti(vita=[(4.7, -14), (-4.7, 14), (-26, -26)], scudo=[(0, 0, 3.8), (31, -40)],
              munizioni=[(-40, 0, 3.8), (31, 1, 0), (38, -9, 3.8), (-38, 23, 4), (28, 30, 4), (0, -40), (0, 40), (-35, -26, 3.6), (22, -20), (-28, 0), (40, 24)])
    return m


def monastero():
    m = Mappa('monastero', 50, 'giorno')
    m.pavimento((-56, -56, 56, 56), ERBA, [(-22, -14, 22, 24, LASTRICATO), (-12, -4, 12, 14, ERBA), (-46, -46, 46, -36, GHIAIA), (-46, 28, 46, 34, GHIAIA), (-30, -36, -22, 28, GHIAIA), (22, -36, 30, 28, GHIAIA), (32, -8, 45, 26, TERRA), (-18, -35, 18, -14, MARMO), (-44, -20, -31, 18, PIASTRELLE), (31, -34, 44, -10, PIASTRELLE)])
    m.confine(48)
    # muro di cinta in pietra con contrafforti, boschi in quota alle spalle
    for i, (a, b, c, d) in enumerate(((-56, -56, 56, -46), (-56, 46, 56, 56), (-56, -46, -46, 46), (46, -46, 56, 46))):
        m.b(a, b, c, d, 0, 5.1 + i * .3, PIETRA)
    for k in (-36, -18, 0, 18, 36):
        m.b(k - .7, -46, k + .7, -45.2, 0, 4.6, PIETRA); m.b(k - .7, 45.2, k + .7, 46, 0, 4.6, PIETRA)
        m.b(-46, k - .7, -45.2, k + .7, 0, 4.6, PIETRA); m.b(45.2, k - .7, 46, k + .7, 0, 4.6, PIETRA)
        m.p('albero', k + 6, -51, 0, 5.1); m.p('albero', k - 7, 51, 90, 5.4); m.p('albero', -51, k + 5, 40, 5.7); m.p('albero', 51, k - 5, 200, 6)
    # chiostro: portico su quattro lati attorno al giardino, loggia sopra
    C = (-22, -14, 22, 24)
    m.pilastri((-12, -8, -4, 4, 8, 12), (-4, 14), 0, 3.6, MARMO, .5, PIETRA); m.pilastri((-12, 12), (.4, 4.8, 9.4), 0, 3.6, MARMO, .5, PIETRA)
    m.stanza(C, 0, 3.6, BEIGE, {'O': [(-10, -7.6, 0, 2.6), (12, 14.4, 0, 2.6)], 'E': [(-10, -7.6, 0, 2.6), (12, 14.4, 0, 2.6)], 'S': [(-1.5, 1.5, 0, 2.8)], 'N': [(-1.5, 1.5, 0, 3)]}, telaio=PIETRA)
    m.solaio((-22.2, -14, 22.2, 24.2), 3.6, 4, LASTRICATO, [(-11.7, -3.7, 11.7, 13.7), (-21, 1, -18.6, 9), (18.6, 1, 21, 9)])
    m.scala(-21, 1, -18.6, 9, 0, 4, 'N', PIETRA, PIETRA); m.scala(18.6, 1, 21, 9, 0, 4, 'S', PIETRA, PIETRA)
    m.stanza((-12.2, -4.2, 12.2, 14.2), 4, 4.9, PIETRA, {'N': [(-2, 2, 0, .9)], 'S': [(-2, 2, 0, .9)], 'O': [(4, 6, 0, .9)], 'E': [(4, 6, 0, .9)]}, t=.4)
    m.muro(-22.2, 23.9, 22.2, 24.2, 4, 4.9, PIETRA, [(-1.5, 1.5, 0, .9)]); m.muro(-22.2, -14, -21.9, 23.9, 4, 4.9, PIETRA, [(16, 21, 0, .9)]); m.muro(21.9, -14, 22.2, 23.9, 4, 4.9, PIETRA, [(16, 21, 0, .9)])
    m.vasca((-2, 3, 2, 7), 0, .9, MARMO, dentro=(PIASTRELLE, .5)); m.b(-.4, 4.6, .4, 5.4, .5, 2, MARMO)
    for x, z in ((-8, 0), (8, 10), (8, 0), (-8, 10)): m.p('albero', x, z, x * 7); m.p('cespuglio', x + 1.8, z + 1)
    m.pp('panchina', 'E', (-13, 7)); m.pp('panchina', 'O', (13, 3)); m.pp('panchina', 'N', (-6, 23)); m.pp('vaso_pianta', 0, (-20.8, 22.8), (20.8, 22.8), (-20.8, -12.8), (20.8, -12.8))
    # chiesa a nord: navata alta, colonne, cantoria collegata alla loggia del chiostro, campanile
    m.stanza((-18, -35, 18, -14), 0, 3.6, PIETRA, {'O': [(-26, -23, 0, 3.2)], 'E': [(-26, -23, 0, 3.2)], 'N': [(-1.6, 1.6, 0, 3.4)], 'S': [(-1.5, 1.5, 0, 3)]}, t=.8)
    m.stanza((-18, -35, 18, -14), 3.6, 9, PIETRA, {'N': [(-15, -10.6, .2, 4.6), (-8, -3.6, .2, 4.6), (3.6, 8, .2, 4.6), (10.6, 15, .2, 4.6)], 'S': [(-15, -12.6, .4, 3), (12.6, 15, .4, 3)], 'O': [(-26, -23, .8, 4)], 'E': [(-26, -23, .8, 4)]}, t=.8)
    m.falde((-18, -35, 18, -14), 9, 4)
    m.pilastri((-12, -4.5, 4.5, 12), (-29.5, -19.5), 0, 9, MARMO, .9, PIETRA)
    m.solaio((-17.2, -18.6, 17.2, -14.8), 3.6, 4, ASSI, [(-10, -18.6, -2, -16.2), (2, -18.6, 10, -16.2)])
    m.scala(-10, -18.6, -2, -16.2, 0, 4, 'O', ASSI); m.scala(2, -18.6, 10, -16.2, 0, 4, 'E', ASSI)
    m.ringhiere((-17.2, -18.6, -10.1, -14.8), 4, 'N', LEGNO_SCURO); m.ringhiere((10.1, -18.6, 17.2, -14.8), 4, 'N', LEGNO_SCURO)
    m.b(-16.5, -28.5, -13, -20.5, 0, .4, MARMO); m.b(13, -28.5, 16.5, -20.5, 0, .4, MARMO)
    for x in (-8, -5.6, 5.6, 8): m.pp('panchina', 'N', (x, -26.5), (x, -23.5))
    m.stanza((18.6, -45, 26, -37.6), 0, 14, PIETRA, {'S': [(21, 23.4, 0, 3)], 'O': [(-42.5, -40, 0, 3)], 'E': [(-42.5, -40, 9.5, 12.5)]}, t=.8); m.b(18.2, -45.4, 26.4, -37.2, 14, 14.4, MARMO); m.b(19.4, -44.2, 25.2, -38.4, 14.4, 16, TEGOLE); m.b(20.6, -43, 24, -39.6, 16, 17.6, TEGOLE)
    # refettorio e cucina a ovest, celle a est, collegati alla loggia da balconi
    for x0, x1, dentro, mat in ((-44, -31, 'E', BEIGE), (31, 44, 'O', BIANCO)):
        z0, z1 = (-20, 18) if x0 < 0 else (-34, -10)
        cz = (z0 + z1) / 2
        lato = [(z0 + 4, z0 + 6.4, 0, 2.6), (cz + 1, cz + 3, 1, 2.5), (z1 - 7, z1 - 4.6, 0, 2.6)]
        m.stanza((x0, z0, x1, z1), 0, 4, mat, {dentro: lato, 'N': [(x0 + 5, x0 + 7.4, 0, 2.6)], 'S': [(x0 + 5, x0 + 7.4, 0, 2.6)]}, telaio=PIETRA)
        m.falde((x0, z0, x1, z1), 4, 2.6, asse='z')
        m.muro(x0 + .4, cz - .15, x1 - .4, cz + .15, 0, 4, mat, [(x0 + 5, x0 + 7.4, 0, 2.6)])
        for i in range(3): m.p('letto', x1 - 2, z0 + 2 + i * 3, 'S') if x0 > 0 else m.p('scrivania', -37.5, z0 + 7 + i * 3.4, 'S')
        m.pp('scaffale', 'E', (x0 + .8, z1 - 4), (x0 + .8, z1 - 6))
    # orto a terrazze a est, tettoia della legna e forno a sud
    for i in range(3):
        m.stanza((33, -4 + i * 9, 44, 2 + i * 9), 0, .7, PIETRA, t=.35); m.b(33.35, -3.65 + i * 9, 43.65, 1.65 + i * 9, 0, .5, TERRA)
        for k in range(4): m.p('cespuglio', 34.8 + k * 2.6, -1 + i * 9, k * 50, .5)
    m.palazzo((-40, 36, -28, 42), 4, PIETRA, finestre='N', porta=('E', 39)); m.scala(-27.75, 36.2, -20.75, 38.6, 0, 4, 'O', PIETRA, PIETRA)
    m.tettoia(-14, 38, 2, 44, 3, TEGOLE, LEGNO_SCURO)
    for i in range(3): m.b(-12 + i * 4.6, 42, -9 + i * 4.6, 43.6, 0, 1.6 - i * .3, ASSI)
    m.palazzo((14, 37, 26, 43), 3.8, BEIGE, finestre='N', porta=('N', 20)); m.scala(26.25, 37.2, 33.25, 39.6, 0, 3.8, 'O', PIETRA, PIETRA); m.b(17, 38.5, 19, 40.5, 3.8, 5.6, MATTONI)
    m.pp('cassa', 0, (-20, 41), (30, 30.5), (-28.5, -20), (28.5, 20)); m.pp('barile', 0, (4, 43), (4.8, 42.2), (-29.2, 26), (35, 38)); m.pp('panchina', 'S', (-10, -44.6), (10, -44.6)); m.pp('albero', 0, (-40, 26), (-36, -30), (-42, -40), (38, 38), (34, -42)); m.pp('lampione', 0, (-24, -37), (24, 31)); m.p('panchina', -24, 0, 'E'); m.p('panchina', 24, 6, 'O')
    m.pp('lampada_muro', 'E', (-17.2, -31), (-17.2, -20.5), y=3); m.pp('lampada_muro', 'O', (17.2, -31), (17.2, -20.5), y=3); m.pp('lampada_muro', 'S', (-7, -34.2), (7, -34.2), y=2.6)
    m.pp('lampada_muro', 'E', (-43.6, -12), (-43.6, 8), (31.4, -17), y=2.4); m.p('lampada_muro', 43.6, -28, 'O', 2.4)
    m.auto = 12
    m.oggetti(vita=[(0, -9), (0, 18), (-14, -39)], scudo=[(0, -28), (0, 21, 4)],
              munizioni=[(-37, -5), (37, -15), (-17, 5, 4), (17, 5, 4), (-14, -16.6, 4), (-34, 39, 4), (24, 40, 3.8), (31, 12), (-26, 10), (9, 30), (38, -40)])
    return m


def acquedotto():
    m = Mappa('acquedotto', 51, 'giorno')
    # torrente in secca (quota -1,6) da nord a sud; l'acquedotto lo scavalca da ovest a est
    m.pavimento((-56, -56, 56, 56), ERBA, [(-9, -56, 9, 56, None), (-46, 16, -9, 21, TERRA), (9, -21, 46, -16, TERRA), (-40, -42, -16, -20, GHIAIA), (16, 20, 40, 42, GHIAIA), (-46, -5, -9, 5, LASTRICATO), (9, -5, 46, 5, LASTRICATO), (-26, 23, -11, 37, ASSI)], spessore=3)
    m.pavimento((-9, -56, 9, 56), GHIAIA, [(-3.5, -56, 3.5, 56, SABBIA)], y=-1.6)
    m.confine(47.6)
    for s in (-1, 1):
        for a, b, h in ((-56, -30, 4.5), (-30, -9, 6.5), (9, 28, 5.5), (28, 56, 7)):
            z0, z1 = sorted((s * 47, s * 56)); x0, x1 = sorted((s * a, s * b))
            m.b(x0, z0, x1, z1, 0, h, ROCCIA); m.pp('albero', 0, ((x0 + x1) / 2, s * 49.5), (x0 + 3, s * 52), y=h)
        for i, (a, b, h) in enumerate(((-47, -20, 6), (-20, 14, 8), (14, 47, 5))):
            x0, x1 = sorted((s * 47, s * 56)); z0, z1 = sorted((s * a, s * b))
            m.b(x0, z0, x1, z1, 0, h, ROCCIA); m.pp('albero', 90, (s * 50, (z0 + z1) / 2), (s * 52, z0 + 4), y=h)
        z0, z1 = sorted((s * 48, s * 56)); m.b(-9, z0, 9, z1, -1.6, 5, ROCCIA)
    # acquedotto a due ordini: canale percorribile a quota 6, seconda fila di archi sopra
    luci = [(-44 + i * 8.8, -44 + i * 8.8 + 6.4) for i in range(4)] + [(-6.5, 6.5)] + [(11.2 + i * 8.8, 11.2 + i * 8.8 + 6.4) for i in range(4)]
    m.arcata(-47, -1.6, 47, 1.6, 0, 5.4, ARENARIA, luci, 4.7)
    m.b(-47, -2, 47, 2, 5.4, 6, PIETRA)
    m.arcata(-47, -2, 47, -1.2, 6, 10, ARENARIA, [(-44 + i * 4.4, -44 + i * 4.4 + 3.2) for i in range(20) if i not in (8, 9, 10)], 3)
    m.b(-47, -2.3, 47, -.9, 10, 10.6, PIETRA)
    m.muro(-47, 1.7, 47, 2, 6, 6.8, PIETRA, [(-26, -23.4, 0, .8), (23.4, 26, 0, .8), (-1.5, 1.5, 0, .8)])
    m.scala(-26, 2.3, -23.4, 14.3, 0, 6, 'N', PIETRA, PIETRA); m.scala(23.4, 2.3, 26, 14.3, 0, 6, 'N', PIETRA, PIETRA)
    for x in (-9, 6.5): m.b(x, -1.6, x + 2.5, 1.6, -1.6, 0, ARENARIA)
    # ponte di pietra accanto alle arcate, passerelle di legno a nord e a sud, rampe nelle sponde
    m.b(-9, 2.6, 9, 6.6, -.5, 0, PIETRA); m.b(-9, 2.6, 9, 2.9, 0, .8, PIETRA); m.b(-9, 6.3, 9, 6.6, 0, .8, PIETRA); m.b(-1, 2.9, 1, 6.3, -1.6, -.5, PIETRA)
    for z in (-28, 30):
        m.b(-9, z - 1.2, 9, z + 1.2, -.2, 0, ASSI); m.ringhiere((-9, z - 1.2, 9, z + 1.2), 0, 'NS', LEGNO_SCURO)
        m.pilastri((-4, 4), (z - 1, z + 1), -1.6, -.2, LEGNO_SCURO, .3)
    for x0, z0, v in ((-9, -20, 'N'), (6, -14, 'S'), (-9, 12, 'N'), (6, 18, 'S'), (6, -42, 'N'), (-9, 38, 'S')):
        m.rampa(x0, z0, x0 + 3, z0 + 5, -1.6, 0, v, TERRA)
    for x, z, l in ((-5, -36, 1.6), (5, -24, 1.2), (4.6, 12, 1.8), (-4.6, 22, 1.4), (0, -9, 1.3), (5, 40, 1.5), (0, 16, 1.1)):
        m.b(x - l, z - l * .7, x + l, z + l * .7, -1.6, -1.6 + l * .8, ROCCIA)
    # villa in rovina (nord-ovest): stanze scoperchiate attorno al peristilio
    m.b(-39, -41, -17, -21, 0, .3, MARMO)
    m.stanza((-39, -41, -17, -21), .3, 2.9, ARENARIA, {'S': [(-30, -26, 0, 2.6), (-22, -19, 1, 2.6)], 'E': [(-38, -34, 0, 2.6), (-28, -24, .8, 2.6)], 'O': [(-32, -29, 0, 2.6)], 'N': [(-37, -33, 1.1, 2.6), (-24, -21, 0, 2.6)]}, t=.7)
    m.muro(-32, -40.3, -31.4, -29, .3, 3.6, ARENARIA, [(-37, -34, 0, 3.3)]); m.muro(-31.4, -29.6, -17.7, -29, .3, 2.2, ARENARIA, [(-26, -22, 0, 1.9)])
    m.pilastri((-29, -24.5, -20), (-37.5, -32), .3, 4.3, MARMO, .7, PIETRA); m.b(-29.5, -38, -19.5, -37, 4.3, 4.9, MARMO)
    m.b(-37.5, -27, -35.8, -22.5, .3, 1, MARMO); m.b(-24.8, -26, -21, -25.2, .3, .9, MARMO); m.b(-16.4, -30, -14.4, -29.2, 0, .7, MARMO)
    # mulino a due piani sulla sponda (sud-ovest)
    m.stanza((-26, 23, -11, 37), 0, 3.4, PIETRA, {'E': [(28.6, 31.4, 0, 2.6)], 'N': [(-18, -15.6, 0, 2.6)], 'O': [(28, 30.4, 0, 2.6), (33, 34.6, 1, 2.4)], 'S': [(-20, -17.6, 0, 2.6)]}, t=.6, telaio=LEGNO_SCURO)
    m.solaio((-26, 23, -11, 37), 3.4, 3.7, ASSI, [(-24.8, 24.4, -22.6, 31)]); m.scala(-24.8, 24.4, -22.6, 31, 0, 3.7, 'S', ASSI)
    m.stanza((-26, 23, -11, 37), 3.7, 6.8, PIETRA, {'E': [(29, 31, 0, 2.6)], 'N': [(-20, -17, .9, 2.4)], 'O': [(26, 29, .9, 2.4)], 'S': [(-16, -13, .9, 2.4)]}, t=.6, telaio=LEGNO_SCURO)
    m.falde((-26, 23, -11, 37), 6.8, 3.4)
    m.passerella(-11, 28.8, -9, 31.2, 3.7, ASSI, 'NS', LEGNO_SCURO, [(-9.3, 29), (-9.3, 31)]); m.b(-14.5, 32, -12.5, 34, 0, .9, PIETRA); m.p('barile', -13, 24.6); m.p('barile', -13.9, 24.4); m.pp('bancale', 'S', (-24, 35.4)); m.p('cassa', -24, 35.4, 0, .15); m.p('scrivania', -14, 35, 'N', 3.7); m.p('letto', -24.6, 34.8, 'N', 3.7)
    # cascina (sud-est): casa, fienile passante, tetto basso raggiungibile
    m.palazzo((32, 25, 43, 34), 6, BEIGE, finestre='NOS', piani=2, porta=('O', 29)); m.falde((32.3, 25.3, 42.7, 33.7), 6, 2.6)
    m.stanza((16, 33, 30, 43), 0, 3.6, MATTONI, {'N': [(20, 25, 0, 3)], 'S': [(20, 25, 0, 3)], 'O': [(37, 39.4, 0, 2.6)], 'E': [(36, 38.4, 0, 2.6)]}, t=.4, telaio=LEGNO_SCURO)
    m.tetto((16, 33, 30, 43), 3.6, TEGOLE); m.scala(30.35, 39.6, 37.35, 42, 0, 3.9, 'O', PIETRA, PIETRA)
    m.b(16.8, 40, 19, 42.4, 0, 1.4, SABBIA); m.b(26.4, 34, 29, 35.8, 0, 1.2, SABBIA); m.b(27.4, 34, 29, 35.8, 1.2, 2.4, SABBIA)
    # oliveto a terrazze (nord-est)
    m.b(14, -46, 46, -34, 0, 1.2, ERBA); m.muro(13.6, -34, 46, -33.6, 0, 1.4, PIETRA, [(18, 21, 0, 1.4), (34, 37, 0, 1.4)])
    m.scala(18, -33.6, 21, -31.6, 0, 1.2, 'N', PIETRA); m.scala(34, -33.6, 37, -31.6, 0, 1.2, 'N', PIETRA)
    m.b(28, -46, 46, -41, 1.2, 2.6, ERBA); m.scala(30, -41, 33, -38.6, 1.2, 2.6, 'N', PIETRA)
    m.palazzo((36, -30, 44, -23), 3.6, PIETRA, finestre='OS', porta=('O', -26)); m.scala(28.75, -26.8, 35.75, -24.4, 0, 3.6, 'E', PIETRA, PIETRA)
    m.pp('albero', 0, (18, -40), (24, -37), (31, -36), (40, -37.5), y=1.2); m.pp('albero', 60, (36, -43.5), (43, -43), y=2.6); m.pp('albero', 0, (16, -26), (24, -20), (-42, 24), (-36, 32), (-34, 42), (-44, -12), (-14, -14), (42, 14), (14, 14)); m.pp('cespuglio', 0, (-12, -40), (12, -30), (-40, 38), (30, 16), (-30, 12), (12, 44), (-14, 44))
    m.pp('banco_mercato', 'S', (-34, -8), (-38, -8)); m.p('furgone', 38, 9, 90); m.pp('cassa', 0, (-30, 9), (14, -8), (29, -14), (-16, 10)); m.pp('barile', 0, (30.2, -14.6), (-31, 10)); m.pp('panchina', 'N', (-20, 19), (18, -8.4)); m.vasca((-40, 14, -34, 18), 0, .9, PIETRA, dentro=(PIASTRELLE, .5))
    m.auto = 12
    m.oggetti(vita=[(0, -20, -1.6), (0, 25, -1.6), (-24, -34.8, .3)], scudo=[(0, 0, 6), (-18, 33, 3.7)],
              munizioni=[(-36, 0, 6), (36, 0, 6), (23, 38), (26, -40, 1.2), (40, -26, 3.6), (-35, -38, .3), (-18, 28), (0, 5), (36, 18), (-36, 24), (0, -40, -1.6)])
    return m


def bastione():
    m = Mappa('bastione', 50, 'giorno')
    F = 1.6  # profondita' del fossato
    m.pavimento((-56, -56, 56, 56), ERBA, [(-39, -39, 39, 39, None), (-32, -32, 32, 32, GHIAIA), (-14, -14, 14, 14, LASTRICATO), (-3, -14, 3, 14, LASTRICATO), (-4, 14, 4, 32, LASTRICATO), (-4, -32, 4, -14, LASTRICATO)], spessore=3)
    for r in ((-39, -39, 39, -32), (-39, 32, 39, 39), (-39, -32, -32, 32), (32, -32, 39, 32)): m.b(*r, -3, -F, TERRA)
    m.confine(48)
    for i, (a, b, c, d) in enumerate(((-56, -56, 56, -47), (-56, 47, 56, 56), (-56, -47, -47, 47), (47, -47, 56, 47))):
        m.b(a, b, c, d, 0, 4 + i * .4, ROCCIA)
    for k in (-34, -20, -8, 8, 21, 35):
        m.p('albero', k, -50, k, 4); m.p('albero', k + 3, 50.5, k, 4.4); m.p('albero', -50, k, k, 4.8); m.p('albero', 50, k + 2, k, 5.2)
    # cinta: cortine cave con camminamento a 4,2, porte ai quattro lati, bastioni pieni agli angoli
    for s in (-1, 1):
        for v in 'xz':
            def r(a0, b0, a1, b1):  # lungo il lato, poi verso l'esterno
                b0, b1 = sorted((s * b0, s * b1))
                return (a0, b0, a1, b1) if v == 'x' else (b0, a0, b1, a1)
            for a, b in ((-20, -2.4), (2.4, 20)):
                m.b(*r(a, 27, b, 32), 0, 4.2, PIETRA)
            m.b(*r(-2.4, 27, 2.4, 32), 3.4, 4.2, PIETRA)
            for i in range(9): m.b(*r(-19.2 + i * 4.4, 31.3, -16 + i * 4.4, 32), 4.2, 5.4, PIETRA)
            m.b(*r(-2.4, 32, 2.4, 39), -.3, 0, ASSI); m.b(*r(-1.6, 35, 1.6, 36), -F, -.3, PIETRA)
        for t in (-1, 1):
            x0, x1 = sorted((s * 20, s * 35)); z0, z1 = sorted((t * 20, t * 35))
            m.b(x0, z0, x1, z1, -F, 4.2, PIETRA)
            m.b(x0 - .2, z0 - .2, x1 + .2, z1 + .2, 3.7, 3.95, ARENARIA)
            ex = (x1 - .8, x1) if s > 0 else (x0, x0 + .8); ez = (z1 - .8, z1) if t > 0 else (z0, z0 + .8)
            m.muro(ex[0], z0, ex[1], z1, 4.2, 5.4, PIETRA, [(t * 27.5 - 4, t * 27.5 - 2.6, .3, 1.2), (t * 27.5 + 2, t * 27.5 + 3.4, .3, 1.2)])
            m.muro(x0 if s > 0 else x0 + .8, ez[0], x1 - .8 if s > 0 else x1, ez[1], 4.2, 5.4, PIETRA, [(s * 27.5 - 4, s * 27.5 - 2.6, .3, 1.2), (s * 27.5 + 2, s * 27.5 + 3.4, .3, 1.2)])
            m.b(s * 26 - 2.5, t * 26 - 2.5, s * 26 + 2.5, t * 26 + 2.5, 4.2, 5, PIETRA) if s == t else m.p('cassa', s * 24, t * 27, 0, 4.2)
    # rampe interne ai bastioni e discese nel fossato
    m.rampa(-20, -27, -10, -23.6, 0, 4.2, 'O', LASTRICATO); m.rampa(10, 23.6, 20, 27, 0, 4.2, 'E', LASTRICATO)
    m.rampa(23.6, -20, 27, -10, 0, 4.2, 'N', LASTRICATO); m.rampa(-27, 10, -23.6, 20, 0, 4.2, 'S', LASTRICATO)
    for x0, z0, x1, z1, v in ((-14, -39, -8, -36, 'O'), (8, 36, 14, 39, 'E'), (36, -14, 39, -8, 'N'), (-39, 8, -36, 14, 'S'), (8, -39, 14, -36, 'E'), (-14, 36, -8, 39, 'O')):
        m.rampa(x0, z0, x1, z1, -F, 0, v, TERRA)
    # mastio centrale: due piani, scala interna, terrazza merlata
    K = (-9, -9, 9, 9)
    m.stanza(K, 0, 4, ARENARIA, {l: [(-1.5, 1.5, 0, 2.8), (4.5, 5.7, 1.3, 2.6)] for l in 'NSOE'}, t=1, telaio=PIETRA)
    m.solaio(K, 4, 4.3, ASSI, [(-7.8, -5, -5.4, 4)]); m.scala(-7.8, -5, -5.4, 4, 0, 4.3, 'N', PIETRA)
    m.stanza(K, 4.3, 8, ARENARIA, {'N': [(-1.4, 1.4, 0, 2.6), (-6, -4.8, 1, 2.5)], 'S': [(-1.4, 1.4, 0, 2.6), (4.8, 6, 1, 2.5)], 'O': [(-.6, .6, 1, 2.5)], 'E': [(-.6, .6, 1, 2.5)]}, t=1, telaio=PIETRA)
    m.solaio((-9.3, -9.3, 9.3, 9.3), 8, 8.3, PIETRA, [(5.4, -4, 7.8, 5)]); m.scala(5.4, -4, 7.8, 5, 4.3, 8.3, 'S', PIETRA)
    for i in range(6):
        k = -9.3 + i * 3.4
        for q in (-9.3, 8.7): m.b(k, q, k + 1.6, q + .6, 8.3, 9.5, PIETRA)
        if 0 < i < 5:
            for q in (-9.3, 8.7): m.b(q, k, q + .6, k + 1.6, 8.3, 9.5, PIETRA)
    m.b(-2, -2, 2, 2, 0, .5, PIETRA); m.p('cassa_militare', 4, -6, 0); m.p('cassa_militare', 4, -7.2, 0); m.p('banco_mercato', -3, 6.5, 'N')
    # ponti levatoi dal mastio alle cortine
    m.passerella(-1.3, -27, 1.3, -9, 4.2, ASSI, 'OE', LEGNO_SCURO, [(-1.1, -18), (1.1, -18)]); m.passerella(-1.3, 9, 1.3, 27, 4.2, ASSI, 'OE', LEGNO_SCURO, [(-1.1, 18), (1.1, 18)])
    # cortile: caserma, stalla, pozzo, casse
    m.stanza((13, -21, 23, -13), 0, 3.4, BEIGE, {'O': [(-18, -15.6, 0, 2.6)], 'S': [(17, 19.4, 0, 2.6)], 'E': [(-18, -16, 1, 2.4)]}, telaio=LEGNO_SCURO); m.falde((13, -21, 23, -13), 3.4, 2.2)
    m.stanza((-23, 13, -13, 21), 0, 3.4, BEIGE, {'E': [(15.6, 18, 0, 2.6)], 'N': [(-19.4, -17, 0, 2.6)], 'O': [(16, 18, 1, 2.4)]}, telaio=LEGNO_SCURO); m.falde((-23, 13, -13, 21), 3.4, 2.2)
    m.pp('letto', 'S', (15, -18.8), (21, -18.8)); m.pp('scaffale', 'N', (-16, 20.2), (-20, 20.2))
    m.tettoia(-22, -20, -13, -14, 3, TEGOLE, LEGNO_SCURO); m.pp('barile', 0, (-20, -18.5), (-19.2, -18.8), (-15, -15.4)); m.p('cassa', -17, -18, 10)
    m.vasca((15.5, 15.5, 18.5, 18.5), 0, 1, PIETRA, dentro=(PIASTRELLE, .6)); m.pp('sacchi_sabbia', 'S', (-7, -21), (7, 21), (17, 6), (-17, -6)); m.pp('sacchi_sabbia', 'E', (20, 0), (-20, 0), (12, -6)); m.pp('cassa', 0, (24, 5), (-24, -5), (8, 24), (-8, -24.6))
    # spalti esterni: rivellini davanti alle porte
    for x, z in ((0, -43), (0, 43)): m.b(x - 4, z - .8, x + 4, z + .8, 0, 1.4, PIETRA)
    for x, z in ((-43, 0), (43, 0)): m.b(x - .8, z - 4, x + .8, z + 4, 0, 1.4, PIETRA)
    for x, z in ((-42, -42), (42, 42), (42, -42), (-42, 42)): m.b(x - 1.6, z - 1.6, x + 1.6, z + 1.6, 0, 1.5, ROCCIA)
    m.pp('sacchi_sabbia', 'N', (-20, -42), (20, 42), (24, -42), (-24, 42)); m.pp('sacchi_sabbia', 'O', (-42, 20), (42, -20), (42, 22), (-42, -22)); m.pp('cespuglio', 0, (-30, -43), (30, 44), (44, -30), (-44, 30), (12, 44), (-12, -44))
    m.pp('lampada_muro', 'S', (-4, -8), (3.4, -8), y=2.6); m.pp('lampada_muro', 'N', (-4, 8), (3.4, 8), y=2.6); m.pp('lampada_muro', 'S', (-3, -8), (3, -8), y=6.6)
    m.auto = 12
    m.oggetti(vita=[(0, 0, .5), (0, -29.5, 0), (0, 29.5, 0)], scudo=[(0, 0, 8.3), (29.5, 0)],
              munizioni=[(-29, -23, 4.2), (29, 23, 4.2), (-24, 29, 4.2), (24, -29, 4.2), (3, 5, 4.3), (-37, 5, -1.6), (18, -16), (-18, 16), (43, 10), (-43, -10), (-10, 43)])
    return m


MAPPE = {f.__name__.replace('_', '-'): f for f in (bazar, quattro_torri, anello, dogana, monastero, acquedotto, bastione)}


