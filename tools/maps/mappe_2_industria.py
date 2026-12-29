"""Arene industriali e di montagna: cantiere, fonderia, ghiacciaia, scalo merci, osservatorio, trincee, cisterna."""
from kit import *


def cantiere():
    m = Mappa('cantiere', 50, 'giorno')
    S = (10, 12, 38, 40)   # scavo delle fondazioni
    m.pavimento((-56, -56, 56, 56), TERRA, [(*S, None), (-47, -10, 47, -3, GHIAIA), (-14, -26, 14, -10, CEMENTO), (-14, -3, 14, 8, CEMENTO), (-46, 16, -20, 44, GHIAIA)], spessore=4)
    m.pavimento(S, CEMENTO_SPORCO, y=-2.2)
    m.confine(48)
    m.quinta('N', -56, -20, 48, 14, MATTONI, piani=4); m.quinta('N', -20, 12, 49, 9, CEMENTO, piani=2); m.quinta('N', 12, 56, 48, 12, BEIGE, piani=3)
    m.quinta('S', -56, -10, 49, 10, BEIGE, piani=3); m.quinta('S', -10, 24, 48, 13, MATTONI, piani=4); m.quinta('S', 24, 56, 49, 8, BIANCO, piani=2)
    m.quinta('O', -48, 0, 49, 11, BIANCO, piani=3); m.quinta('O', 0, 49, 48, 8, MATTONI, piani=2)
    m.quinta('E', -48, 6, 49, 9, MATTONI, piani=2); m.quinta('E', 6, 49, 48, 12, BEIGE, piani=3)
    # recinzione di lamiera: assiti pieni sui lati, cancelli chiusi in rete
    for a, b in ((-47, -8), (8, 47)):
        m.b(a, -47.2, b, -47, 0, 2.4, LAMIERA); m.b(a, 47, b, 47.2, 0, 2.4, LAMIERA); m.b(-47.2, a, -47, b, 0, 2.4, LAMIERA); m.b(47, a, 47.2, b, 0, 2.4, LAMIERA)
    for k in (-6, -2, 2, 6):
        m.p('rete', k * .85, -47.1); m.p('rete', k * .85, 47.1); m.p('rete', -47.1, k * .85, 90); m.p('rete', 47.1, k * .85, 90)
    # palazzo in costruzione: telaio di cemento a tre livelli, vano scale, muri incompleti
    X, Z = (-13, -4.4, 4.4, 13), (-25, -15.3, -2, 7)
    m.pilastri(X, Z, 0, 3.7, CEMENTO, .7); m.pilastri(X[1:], Z, 4, 7.7, CEMENTO, .7); m.pilastri(X[:1], Z[:2], 4, 7.7, CEMENTO, .7); m.pilastri(X[:3], (-25, -15.3), 8, 11, CEMENTO, .7); m.pilastri(X[3:], (-15.3,), 8, 11, CEMENTO, .7)
    m.solaio((-14, -26, 14, 8), 3.7, 4, CEMENTO, [(-3, -8.6, 3, -3), (6, -14, 8.4, -6), (-14, -1.5, -9, 8)])
    m.solaio((-14, -26, 14, -3), 7.7, 8, CEMENTO, [(-3, -8.6, 3, -3), (9.2, -14, 11.6, -6), (8, -26, 14, -20)])
    m.scala(6, -14, 8.4, -6, 0, 4, 'N', CEMENTO, CEMENTO_SPORCO); m.scala(9.2, -14, 11.6, -6, 4, 8, 'S', CEMENTO)
    m.muro(-14, -26, 14, -25.7, 0, 3.7, MATTONI, [(-10.5, -7.5, 0, 2.7), (-2, 1, .9, 2.6), (6.5, 9.5, 0, 2.7)])
    m.muro(-14, -25.7, -13.7, -8, 0, 3.7, MATTONI, [(-22, -19, .9, 2.6), (-13, -10.6, 0, 2.7)]); m.muro(13.7, -14, 14, -4, 0, 2.2, MATTONI)
    m.muro(-14, -26, 2, -25.7, 4, 7.7, MATTONI, [(-11, -8, .9, 2.6), (-4, -1, .9, 2.6)]); m.muro(-14, -25.7, -13.7, -16, 4, 6, MATTONI); m.muro(13.7, -10, 14, 6, 4, 5.1, MATTONI)
    m.muro(-9.1, -14, -8.9, -3, 0, 3.7, CARTONGESSO, [(-12, -10, 0, 2.6), (-6, -4, 0, 2.6)]); m.muro(-8, -12.6, 5.6, -12.4, 4, 7.7, CARTONGESSO, [(-6, -4, 0, 2.6), (2, 4, 0, 2.6)])
    m.ringhiere((-3.1, -8.7, 3.1, -2.9), 4, 'OE', GIALLO); m.ringhiere((-3.1, -8.7, 3.1, -2.9), 8, 'NOE', GIALLO); m.ringhiera(-14, -3.1, -3.2, -3.1, 8, GIALLO)
    for x in X:
        for z in (-15.3, -25)[:1 + (x < 13)]: m.d(x - .2, z - .2, x + .2, z + .2, 11, 11.7, RUGGINE)
    # ponteggio sul fronte ovest e rampa di tavole
    for q in (4, 8):
        m.b(-17, -24, -14, -8, q - .12, q, ASSI); m.ringhiera(-16.9, -24, -16.9, -8, q, ACCIAIO)
    for z in (-23.9, -18.7, -13.4, -8.3): m.b(-17.2, z, -17, z + .2, 0, 9.4, ACCIAIO)
    m.scala(-17, -8, -14.6, 0, 0, 4, 'N', ASSI)
    # scavo: muri di fondazione, pilastri di ripresa, rampa carrabile e scala
    x0, z0, x1, z1 = S
    m.rampa(x0, z0 + 2, x0 + 12, z0 + 8, -2.2, 0, 'O', TERRA)
    m.scala(x1 - 2.4, z1 - 6, x1, z1, -2.2, 0, 'S', ASSI)
    m.scala(x1 - 6, z0, x1, z0 + 2.4, -2.2, 0, 'E', ASSI)
    for z in (24, 34): m.muro(16, z, 34, z + .5, -2.2, -.2, CEMENTO, [(19, 21.4, 0, 2), (28, 31, 0, 2)])
    m.muro(24, 24.5, 24.5, 34, -2.2, -.2, CEMENTO, [(28, 30.4, 0, 2)])
    for x in (16.2, 24.2, 33.7): m.b(x - .35, 23.9, x + .35, 24.6, -.2, 1.4, CEMENTO); m.b(x - .35, 33.9, x + .35, 34.6, -.2, 1.4, CEMENTO)
    m.b(9.4, 27.8, 38.6, 30.2, .01, .13, ASSI); m.ringhiere((10, 27.8, 38, 30.2), .13, 'NS', GIALLO)
    # gru a torre: base di cemento, traliccio, braccio sopra il cantiere
    m.b(19, -10, 23, -6, 0, 1, CEMENTO)
    m.p('traliccio', 21, -8, 0, 1); m.p('traliccio', 21, -8, 0, 7); m.p('traliccio', 21, -8, 0, 13)
    m.b(20.3, -8.7, 21.7, -7.3, 19, 21, GIALLO); m.d(-14, -8.5, 34, -7.5, 21, 22, GIALLO); m.b(30, -9, 34, -7, 19.6, 21, CEMENTO); m.d(-6.05, -8.05, -5.95, -7.95, 13, 21, ACCIAIO); m.b(-8, -8.6, -4, -7.4, 12.6, 13, ACCIAIO)
    # baracche di cantiere (nord-ovest): container-ufficio su due livelli
    for z in (-42, -37): m.container(-42, z, 'x', CONT_BLU, 0, 9)
    m.container(-42, -42, 'x', BIANCO, 2.6, 9); m.b(-42, -39.5, -33, -37.05, 2.4, 2.6, GRIGLIATO); m.scala(-32.95, -37, -27, -34.6, 0, 2.6, 'O', GRIGLIATO, ACCIAIO)
    m.palazzo((-28, -44, -21, -40), 2.8, BIANCO, finestre='S', zoccolo=None, porta=('S', -23)); m.p('cartello', -26, -36); m.pp('auto', 'E', (-24, -31), (-38, -28)); m.pp('bidone', 0, (-32, -43.8), (-31.2, -43.8))
    # deposito materiali (sud-ovest): mattoni, tubi, inerti, tettoia ferro
    for x, z in ((-42, 20), (-42, 24), (-38, 20), (-34, 26), (-30, 20)):
        m.p('bancale', x, z); m.b(x - .55, z - .45, x + .55, z + .45, .15, 1.2, MATTONI)
    m.tettoia(-45, 32, -29, 40, 3.6, LAMIERA, ACCIAIO)
    for i in range(3): m.b(-43, 33.5 + i * 2, -33, 34.3 + i * 2, 0, .4 + i * .4, RUGGINE)
    for x, mat, h in ((-26, SABBIA, 1.6), (-26, GHIAIA, 1.2)):
        z = 20 if mat == SABBIA else 27
        m.rampa(x - 2.5, z, x, z + 5, 0, h, 'E', mat); m.rampa(x, z, x + 2.5, z + 5, 0, h, 'O', mat)
    for z in (19.4, 26, 32.6): m.b(-29, z - .3, -23, z + .3, 0, 1.4, CEMENTO)
    m.stanza((-16, 28, -2, 42), 0, 4, CEMENTO, {'N': [(-12, -7, 0, 3.2)], 'E': [(33, 36, 0, 2.7)], 'O': [(38, 40.4, 0, 2.6), (31, 34, 1, 2.6)], 'S': []}, t=.3)
    m.tetto((-16, 28, -2, 42), 4, LAMIERA); m.scala(-1.65, 29, 5.35, 31.4, 0, 4.3, 'O', GRIGLIATO, CEMENTO_SPORCO)
    m.pp('scaffale', 'N', (-14, 41.4), (-11, 41.4)); m.p('quadro_elettrico', -2.3, 40, 'O', .8); m.p('cassa', -4, 30, 8); m.p('banco_mercato', -8, 38, 'N')
    # silo del cemento e betoniere (nord-est)
    for x in (30, 35):
        for dx in (-1.2, 1.2):
            for dz in (-1.2, 1.2): m.b(x + dx - .15, -38 + dz - .15, x + dx + .15, -38 + dz + .15, 0, 3, ACCIAIO)
        m.b(x - 1.6, -39.6, x + 1.6, -36.4, 3, 9, BIANCO); m.b(x - .9, -38.9, x + .9, -37.1, 2, 3, ACCIAIO)
    m.container(38, -30, 'z', CONT_ROSSO); m.container(41.5, -30, 'z', RUGGINE); m.container(20, -30, 'x', CONT_BLU); m.container(20, -30, 'x', RUGGINE, 2.6); m.cassa(18.9, -28.7, 1.3); m.cassa(18.9, -30.1, 1.3); m.cassa(19, -28.7, 1.2, 1.3)
    m.p('furgone', 24, -42, 90); m.p('furgone', -24, -6, 80); m.p('furgone', 30, 3, 270); m.pp('new_jersey', 'S', (-20, 2), (-22.5, 2), (18, 2), (6, -34), (8.6, -34)); m.pp('new_jersey', 'E', (8, 16), (8, 22), (8, 34), (41, 20), (41, 32)); m.pp('barile', 0, (28, -20), (28.8, -20.4), (-20, 40), (42, 42)); m.pp('cassa', 0, (0, 14), (1.5, 14.4), (42, -14), (-40, -14), (-6, 4), (5, -36)); m.pp('sacchi_sabbia', 'S', (-40, 6), (-36, 6), (28, 44), (32, 44)); m.pp('lampione', 0, (-20, -12), (18, 10), (-20, 14), (42, 0))
    m.auto = 12
    m.oggetti(vita=[(-11, -20), (21, 29, -2.2), (-9, 34)], scudo=[(0, -20, 8), (30, 29, .13)],
              munizioni=[(9, 4, 4), (-12, -20, 4), (-11, -10, 8), (-40, -38, 2.6), (-37, 30), (-5, 35, 4.3), (28, 37.5, -2.2), (34, -34), (0, 22), (-30, 0), (40, 8)])
    return m


def fonderia():
    m = Mappa('fonderia', 51, 'nuvoloso')
    m.pavimento((-56, -56, 56, 56), CEMENTO_SPORCO, [(-42, -22, 12, 22, CEMENTO), (12, -6, 47, 6, ASFALTO), (-46, 28, 46, 36, ASFALTO), (16, -46, 46, -14, GHIAIA)])
    m.confine(49)
    m.quinta('N', -56, -14, 48, 9, MATTONI, piani=2); m.quinta('N', -14, 14, 49, 14, LAMIERA, luci=False); m.quinta('N', 14, 56, 48, 7, MATTONI, piani=1, passo=6)
    m.quinta('S', -56, -24, 49, 12, LAMIERA, luci=False); m.quinta('S', -24, 20, 48, 9, MATTONI, piani=2); m.quinta('S', 20, 56, 49, 11, MATTONI, piani=2)
    m.quinta('O', -48, 8, 49, 10, MATTONI, piani=2); m.quinta('O', 8, 49, 48, 7, LAMIERA, luci=False)
    m.quinta('E', -48, -6, 49, 12, LAMIERA, luci=False); m.quinta('E', -6, 49, 48, 8, MATTONI, piani=2, porta=('O', 0, ACCIAIO))
    # ciminiere dietro i fabbricati
    for x, z, h in ((-34, -53, 26), (-26, -53, 22), (40, 53, 24)): m.b(x - 1.3, z - 1.3, x + 1.3, z + 1.3, 5, h, MATTONI); m.b(x - 1.6, z - 1.6, x + 1.6, z + 1.6, h, h + .8, CEMENTO)
    # capannone fusorio: 54 x 44, muri di mattoni con finestroni, shed e lucernari
    H = (-42, -22, 12, 22)
    fin = lambda a, n: [(a + i * 6, a + i * 6 + 4, 0, 2.6) for i in range(n)]
    m.stanza(H, 0, 5, MATTONI, {'E': [(-15, -10, 0, 4.4), (-3, 3, 0, 4.6), (10, 14, 0, 3.2)], 'O': [(-14, -11, 0, 3), (8, 12, 0, 4)], 'N': [(-34, -30, 0, 3.6), (-12, -8, 0, 3.6), (2, 4.4, 0, 2.7)], 'S': [(-36, -32, 0, 3.6), (-18, -15, 0, 3), (0, 5, 0, 4)]}, t=.6)
    m.stanza(H, 5, 9, MATTONI, {'N': fin(-39, 8), 'S': fin(-39, 8), 'E': fin(-19, 6), 'O': fin(-19, 6)}, t=.6)
    for i in range(4):   # travi e falde a shed con strisce di luce tra una e l'altra
        x = -42.3 + i * 13.7
        m.b(x, -22.3, x + 10.4, 22.3, 9, 9.3, LAMIERA); m.rampa(x, -22.3, x + 9, 22.3, 9.3, 11.2, 'O', LAMIERA)
        m.b(x + 10.4, -21.4, x + 10.9, 21.4, 8.4, 9.3, ACCIAIO)
    m.pilastri((-28.5, -14.8, -1.1), (-9, 9), 0, 9, ACCIAIO, .6)
    # tre forni sul lato nord, fossa di colata al centro, siviera sul carroponte
    for x in (-36, -21, -4):
        m.b(x - 3, -20.5, x + 3, -14.5, 0, 4.6, MATTONI); m.b(x - 3.2, -20.7, x + 3.2, -14.3, 4.6, 5, ACCIAIO); m.b(x - 1.4, -19, x + 1.4, -16, 5, 8.9, RUGGINE)
        m.d(x - 1.2, -14.5, x + 1.2, -14.3, .8, 2.4, ACCIAIO); m.d(x - .9, -14.3, x + .9, -14.22, 1, 2.2, GIALLO); m.b(x - 1, -14.2, x + 1, -11.5, 0, .5, CEMENTO)
    m.b(-34, -4.5, -6, -4, 0, .9, CEMENTO); m.b(-34, 4, -6, 4.5, 0, .9, CEMENTO)
    for i in range(6): m.b(-32 + i * 4.6, -2, -29.4 + i * 4.6, 2, 0, .7, RUGGINE)
    m.d(-41.4, -5.9, 11.4, -5.3, 7.6, 8.2, GIALLO); m.d(-41.4, 5.3, 11.4, 5.9, 7.6, 8.2, GIALLO); m.d(-19, -7, -17.6, 7, 8.2, 8.9, GIALLO); m.b(-19.8, -1.5, -16.8, 1.5, 4.6, 6.8, ACCIAIO); m.d(-18.4, -.1, -18.2, .1, 6.8, 8.2, ACCIAIO)
    # passerelle a 4: anello interno con due scale, ramo sopra la fossa
    m.passerella(-41.4, 12, 11.4, 14.4, 4.2, GRIGLIATO, 'S', ACCIAIO, [(-35, 12.3), (-22, 12.3), (-8, 12.3), (5, 12.3)])
    m.ringhiera(-41.4, 12.05, -13.2, 12.05, 4.2); m.ringhiera(-10.7, 12.05, 8.8, 12.05, 4.2)
    m.passerella(-13, -11.4, -10.8, 12, 4.2, GRIGLIATO, 'OE', ACCIAIO, [(-12.8, -9), (-11, -9)])
    m.b(-32.8, -14.1, -13, -11.4, 4.05, 4.2, GRIGLIATO); m.b(-10.8, -14.1, -.8, -11.4, 4.05, 4.2, GRIGLIATO); m.b(-13, -14.1, -10.8, -11.4, 4.05, 4.2, GRIGLIATO)
    m.ringhiera(-32.8, -11.45, -13.1, -11.45, 4.2); m.ringhiera(-10.7, -11.45, -.8, -11.45, 4.2)
    m.scala(8.9, 4, 11.4, 12, 0, 4.2, 'S', GRIGLIATO); m.scala(-41, -13.9, -32.8, -11.6, 0, 4.2, 'E', GRIGLIATO); m.scala(-41.3, 4, -39, 12, 0, 4.2, 'S', GRIGLIATO)
    m.passerella(12, 12, 19.7, 14.4, 4.2, GRIGLIATO, 'NS', ACCIAIO)
    # officina a est, collegata dalla passerella; cortile lingotti; uffici a nord-est
    m.stanza((19.7, 8, 38, 24), 0, 3.9, MATTONI, {'O': [(16, 19, 0, 3)], 'N': [(24, 28, 0, 3.2), (33, 35.4, 0, 2.6)], 'S': [(28, 32, 0, 3.2)], 'E': [(14, 17, 1, 2.8)]}, t=.4)
    m.tetto((19.7, 8, 38, 24), 3.9, CEMENTO, sporge=0); m.scala(31, 24.05, 33.4, 31, 0, 4.2, 'N', GRIGLIATO, CEMENTO_SPORCO)
    m.pp('banco_mercato', 'E', (21, 21.8)); m.pp('scaffale', 'N', (24, 23.4), (26, 23.4)); m.pp('scaffale', 'S', (30, 8.6)); m.p('cassa', 35, 21, 12); m.p('quadro_elettrico', 37.6, 11, 'O', .8)
    m.b(24, 12, 27, 16, 4.2, 5.6, ACCIAIO); m.b(33, 11, 36, 14, 4.2, 5.4, LAMIERA)
    m.stanza((18, -40, 38, -24), 0, 3.4, BIANCO, {'S': [(22, 24.4, 0, 2.6), (28, 32, 1, 2.5)], 'O': [(-33, -30.6, 0, 2.6)], 'E': [(-36, -33.6, 0, 2.6)], 'N': [(26, 30, 1, 2.5)]}, telaio=ACCIAIO)
    m.muro(27.6, -39.6, 27.8, -24.4, 0, 3.4, CARTONGESSO, [(-38, -36, 0, 2.6), (-28, -26, 0, 2.6)])
    m.tetto((18, -40, 38, -24), 3.4, CEMENTO, parapetto=BIANCO, varchi={'E': [(-30, -27.4)]}); m.scala(38.35, -30, 45, -27.4, 0, 3.7, 'O', GRIGLIATO, CEMENTO_SPORCO)
    m.pp('scrivania', 'S', (22, -36), (25, -36), (33, -30)); m.pp('sedia', 'N', (22, -35), (25, -35), (33, -29)); m.pp('armadietto', 'S', (31, -39.2), (32.1, -39.2), (33.2, -39.2)); m.pp('condizionatore', 'S', (22, -23.9), y=2.3)
    for x, z in ((18, -18), (18, -14), (26, -18), (34, -16), (18, 32), (24, 40), (40, 30)):
        m.b(x, z, x + 3, z + 1.6, 0, .8, RUGGINE); m.b(x + .5, z, x + 2.5, z + 1.6, .8, 1.5, RUGGINE)
    # serbatoi e tubazioni a nord, tettoia del rottame a sud
    for x in (-38, -30, -22): m.b(x - 2.6, -42.6, x + 2.6, -37.4, 0, .5, CEMENTO); m.b(x - 2.2, -42.2, x + 2.2, -37.8, .5, 6, ACCIAIO); m.b(x - 1.4, -41.4, x + 1.4, -38.6, 6, 6.6, ACCIAIO)
    m.d(-35.8, -40.2, -32.2, -39.8, 3, 3.4, GIALLO); m.d(-27.8, -40.2, -24.2, -39.8, 3, 3.4, GIALLO); m.d(-19.8, -40.2, 12, -39.8, 4.4, 4.8, GIALLO)
    for x in (-8, 4): m.b(x - .15, -40.15, x + .15, -39.85, 0, 4.4, ACCIAIO)
    m.b(-16, -34, -8, -30, 0, 1.2, CEMENTO); m.rampa(-8, -34, -3, -30, 0, 1.2, 'O', CEMENTO); m.container(-15.5, -33.6, 'x', CONT_ROSSO, 1.2)
    m.tettoia(-42, 38, -24, 45, 4, LAMIERA); m.b(-41, 41.5, -36, 44.5, 0, 1.2, RUGGINE); m.b(-34, 42, -30, 44.5, 0, 2, RUGGINE)
    m.palazzo((-14, 38, 0, 44), 4, MATTONI, finestre='N', porta=('N', -7, ACCIAIO)); m.scala(.3, 38.6, 7.3, 41, 0, 4, 'O', GRIGLIATO, CEMENTO_SPORCO)
    m.p('vagone', -20, 32, 90); m.p('vagone', 30, 34.5, 90); m.d(-46, 31.2, 40, 31.35, 0, .12, ACCIAIO); m.d(-46, 32.65, 40, 32.8, 0, .12, ACCIAIO)
    m.pp('barile_ruggine', 0, (-30, 16), (-29.2, 16.5), (-30.1, 16.9), (9, 19), (9.8, 18.4), (14, -12), (43, -10)); m.pp('cassa', 0, (8, -18), (6.4, -18.4), (-38, 18), (16, 26), (42, 12), (-45.6, 18)); m.pp('bancale', 'S', (0, 18), (-24, 18)); m.pp('cassa_militare', 'S', (0, 18), (-24, 18), y=.15); m.p('furgone', 30, -2, 270); m.p('furgone', 14.5, -20, 0); m.pp('new_jersey', 'E', (16, -8), (16, 8), (42, -6), (42, 6)); m.pp('lampione', 0, (14, 26), (-45, -26), (44, -18)); m.pp('lampada_muro', 'S', (-35.5, -21.4), (6, -21.4), y=3)
    m.auto = 12
    m.oggetti(vita=[(-20, 7), (37, -2), (-16, -39)], scudo=[(-11.9, 0, 4.2), (28, -32, 3.7)],
              munizioni=[(-34, 13.2, 4.2), (-1.5, -12.5, 4.2), (35, 21, 4.2), (24, -28), (5, 0), (-39, 0), (-7, 41, 4), (40, 40), (-34, 36), (30, 18), (20, -44)])
    return m


def ghiacciaia():
    m = Mappa('ghiacciaia', 51, 'neve')
    m.pavimento((-56, -56, 56, 56), NEVE, [(-16, -10, 16, 10, None), (-47, -10, -16, -4, GHIAIA), (16, 4, 47, 10, GHIAIA), (-34, -40, 10, -18, CEMENTO), (-10, 18, 34, 40, CEMENTO), (24, -25, 38, -14, ASSI), (-38, 14, -24, 25, ASSI)], spessore=2)
    m.pavimento((-16, -10, 16, 10), GHIACCIO, y=-.5)
    m.confine(48)
    for s in (-1, 1):
        for i, (a, b, h) in enumerate(((-56, -34, 7), (-34, -12, 4.5), (-12, 16, 9), (16, 38, 6), (38, 56, 10))):
            z0, z1 = sorted((s * 47, s * 56)); x0, x1 = sorted((s * a, s * b))
            m.b(x0, z0, x1, z1, 0, h, ROCCIA); m.b(x0 + .4, z0 + .3, x1 - .4, z1 - .3, h, h + .5, NEVE)
            if i in (1, 3): m.pp('albero', 0, ((x0 + x1) / 2, s * 51), (x0 + 4, s * 53), y=h + .5)
        for i, (a, b, h) in enumerate(((-47, -22, 5), (-22, 6, 8), (6, 30, 5.6), (30, 47, 7.4))):
            x0, x1 = sorted((s * 47, s * 56)); z0, z1 = sorted((s * a, s * b))
            m.b(x0, z0, x1, z1, 0, h, ROCCIA); m.b(x0 + .3, z0 + .4, x1 - .3, z1 - .4, h, h + .5, NEVE)
            if i in (0, 2): m.pp('albero', 90, (s * 51, (z0 + z1) / 2), (s * 53, z0 + 5), y=h + .5)
    # due magazzini frigoriferi gemelli ruotati: banchina di carico verso il laghetto, celle dentro
    for s in (1, -1):
        def R(x0, z0, x1, z1): return (x0, z0, x1, z1) if s > 0 else (-x1, -z1, -x0, -z0)
        def A(l): return [(a, b, c, d) if s > 0 else (-b, -a, c, d) for a, b, c, d in l]
        N, S_, O, E = ('N', 'S', 'O', 'E') if s > 0 else ('S', 'N', 'E', 'O')
        r = R(-8, 22, 32, 40)
        m.b(*r, 0, 1.2, CEMENTO); m.b(*R(-8, 18, 32, 22), 0, 1.2, CEMENTO); m.b(*R(-8, 17.7, 32, 18), .8, 1.1, GIALLO)
        m.stanza(r, 1.2, 5.6, LAMIERA, {N: A([(-4, 0, 0, 3), (8, 12, 0, 3), (20, 24, 0, 3)]), S_: A([(4, 6.4, 0, 2.6), (26, 28.4, 0, 2.6)]), O: A([(30, 33, 0, 2.8)]), E: A([(28, 31, 0, 2.8)])}, t=.5)
        m.muro(*R(12, 22.5, 12.4, 39.5), 1.2, 5.6, BIANCO, A([(25, 28, 0, 2.8), (34, 37, 0, 2.8)])); m.muro(*R(-7.5, 31, 12, 31.4), 1.2, 5.6, BIANCO, A([(-1, 2, 0, 2.8)]))
        m.tetto(r, 5.6, CEMENTO); m.b(*R(-7.6, 22.4, 31.6, 39.6), 5.9, 6.1, NEVE)
        m.b(*R(-8.6, 17.5, 32.6, 21.7), 4.8, 5, LAMIERA)
        for x in (-7, 2.5, 14, 26): m.b(*R(x, 18, x + .2, 18.2), 1.2, 4.8, ACCIAIO)
        m.scala(*R(14, 15, 18, 17.7), 0, 1.2, 'S' if s > 0 else 'N', CEMENTO); m.rampa(*R(-13, 18.4, -8, 21.6), 0, 1.2, 'E' if s > 0 else 'O', CEMENTO)
        m.scala(*R(32, 28, 34.4, 31), 0, 1.2, 'O' if s > 0 else 'E', CEMENTO); m.scala(*R(3.6, 40, 6.8, 42.4), 0, 1.2, 'N' if s > 0 else 'S', CEMENTO); m.scala(*R(25.6, 40, 28.8, 42.4), 0, 1.2, 'N' if s > 0 else 'S', CEMENTO)
        # blocchi di ghiaccio accatastati e scaffali
        for x, z, h in ((16, 26, 1.2), (16, 28.6, 2.4), (20, 34, 1.2), (24, 26, 1.2), (28, 34.6, 2.4), (-5, 34, 1.2), (-5, 36.6, 2.4), (6, 25, 1.2)):
            m.b(*R(x, z, x + 2.4, z + 1.8), 1.2, 1.2 + h, GHIACCIO)
        for x in (15, 17.4, 19.8): q = R(x, 38.6, x + .01, 38.7); m.p('scaffale', q[0], q[1], N, 1.2)
        for x in (8, 10.4): q = R(x, 32, x + .01, 32.1); m.p('scaffale', q[0], q[1], S_, 1.2)
        # locale compressori e capanno col tetto raggiungibile dal cumulo di neve
        m.palazzo(R(-34, 26, -22, 36), 4.2, MATTONI, fascia=NEVE, finestre=N + E, porta=(E, s * 31, ACCIAIO)); m.rampa(*R(-21.7, 32, -12, 36.2), 0, 4.2, 'O' if s > 0 else 'E', NEVE)
        q = R(-30, 30, -27, 33); m.b(*q, 4.2, 5.4, ACCIAIO)
    # laghetto gelato: sponde inclinate, lastre rotte, isola di ghiaccio e pontile
    m.rampa(-16, -10, -12, 10, -.5, 0, 'O', NEVE); m.rampa(12, -10, 16, 10, -.5, 0, 'E', NEVE)
    for x, z, a, b, h in ((-6, -5, 4, 3, .5), (3, 2, 5, 4, .9), (-8, 4, 3, 3, .3), (7, -7, 3, 2.4, .4)): m.b(x, z, x + a, z + b, -.5, -.5 + h, GHIACCIO)
    m.b(4, 3, 6.4, 5, .4, 2.6, GHIACCIO); m.b(-5, -4.4, -3, -2.6, 0, 1.9, GHIACCIO)
    # nastro trasportatore sopraelevato: collega i tetti bassi dei due piazzali passando sul lago
    m.passerella(-1.3, -14, 1.3, 14, 3.4, GRIGLIATO, 'OE', ACCIAIO, [(-1.1, -9), (1.1, -9), (-1.1, 9), (1.1, 9)])
    m.scala(1.4, -14, 9.4, -11.6, 0, 3.4, 'O', GRIGLIATO, CEMENTO_SPORCO); m.b(-1.3, -14.2, 1.3, -14, 0, 3.4, CEMENTO_SPORCO)
    m.scala(-9.4, 11.6, -1.4, 14, 0, 3.4, 'E', GRIGLIATO, CEMENTO_SPORCO); m.b(-1.3, 14, 1.3, 14.2, 0, 3.4, CEMENTO_SPORCO)
    # rifugi in legno agli altri due angoli
    for s in (1, -1):
        x0, x1 = sorted((s * 24, s * 38)); z0, z1 = sorted((s * -25, s * -14))
        cz, cx = (z0 + z1) / 2, (x0 + x1) / 2
        lati = {'O': [(cz - 1.2, cz + 1.2, 0, 2.6)], 'E': [(cz - 1.2, cz + 1.2, 0, 2.6)], 'N': [(cx - 4, cx - 2, 1, 2.4), (cx + 2, cx + 4, 1, 2.4)], 'S': [(cx - 1.2, cx + 1.2, 0, 2.6)]}
        m.stanza((x0, z0, x1, z1), 0, 3.4, ASSI, lati, telaio=LEGNO_SCURO); m.falde((x0, z0, x1, z1), 3.4, 3, NEVE)
        m.b(cx - .8, z0 + .4, cx + .8, z0 + 1.5, 0, 3.4, PIETRA); m.b(cx - .7, z0 + .5, cx + .7, z0 + 1.4, 3.6, 7.6, PIETRA)
        m.p('letto', x0 + 1.4, z1 - 2, 'N'); m.p('lampada_muro', cx, z0 + 1.5, 'S', 2.3); m.p('panchina', cx + 3.6, cz, 'O'); m.p('scaffale', x1 - .8, z1 - 2.4, 'O')
    # cumuli di neve, mezzi, alberi
    for x, z, a in ((-42, 38, 'N'), (40, -40, 'S'), (-38, 9, 'E'), (38, -8, 'O')): m.rampa(x - 3, z - 3, x + 3, z + 3, 0, 2, a, NEVE)
    m.p('furgone', -24, -12, 100); m.p('furgone', 24, 13, 280); m.p('container', 41, 20, 0); m.p('container', -41, -20, 0); m.pp('cassa', 0, (-18, 14), (18, -14), (20, -13.4), (42, 36), (-42, -36), (38, 14)); m.pp('barile', 0, (-19.4, 14.6), (-20, 13.8), (19, -15.4), (-42, 0)); m.pp('new_jersey', 'E', (-20, -2), (20, 2), (-28, 10), (28, -10)); m.pp('lampione', 0, (-18, -12), (18, 12), (-40, 20), (40, -14)); m.pp('albero', 0, (-42, 24), (-40, 44), (42, -30), (18, -42), (-18, 42), (12, -20), (-12, 21)); m.pp('bancale', 'S', (-10, -13), (10, 13)); m.pp('cassa_militare', 'S', (-10, -13), (10, 13), y=.15)
    for s in (1, -1):
        for x, z, v in ((2, 22.5, 1), (22, 39.5, -1), (-2, 39.5, -1), (30, 22.5, 1), (16, 39.5, -1), (6, 22.5, 1)): m.p('lampada_muro', s * x, s * z, 'S' if s * v > 0 else 'N', 4.4)
    m.auto = 12
    m.oggetti(vita=[(0, -1, -.5), (18, 24.6, 1.2), (-18, -24.6, 1.2)], scudo=[(0, 0, 3.4), (31, -22)],
              munizioni=[(-6, 28, 1.2), (6, -28, 1.2), (28, 31, 1.2), (-28, -31, 1.2), (-31, 22), (-26, 28, 4.2), (26, -28, 4.2), (0, 45), (0, -45), (40, 0), (-40, 6)])
    return m


def scalo_merci():
    m = Mappa('scalo-merci', 50, 'nuvoloso')
    m.pavimento((-56, -56, 56, 56), CEMENTO, [(-56, -8, 56, 10, GHIAIA), (-47, 20, 47, 46, ASFALTO), (-14, -46, 14, -30, ASFALTO)])
    m.confine(48)
    m.quinta('N', -56, -28, 48, 9, MATTONI, piani=2); m.quinta('N', -28, 8, 49, 6, LAMIERA, luci=False); m.quinta('N', 8, 56, 48, 10, CEMENTO, piani=2)
    m.quinta('S', -56, -16, 48, 7, LAMIERA, luci=False); m.quinta('S', -16, 18, 49, 11, MATTONI, piani=3); m.quinta('S', 18, 56, 48, 8, CEMENTO, piani=2)
    for l in 'OE':   # la ferrovia entra ed esce da due gallerie
        m.quinta(l, -48, -9, 48, 8, MATTONI, piani=2); m.quinta(l, 11, 48, 48, 7, CEMENTO, piani=1)
        x0, x1 = (-56, -48) if l == 'O' else (48, 56)
        m.b(x0, -9, x1, 11, 5.4, 8.5, PIETRA); m.b(x0, -9, x1, -7.5, 0, 5.4, PIETRA); m.b(x0, 9.5, x1, 11, 0, 5.4, PIETRA)
        f = (-51, -50.8) if l == 'O' else (50.8, 51); m.b(f[0], -7.5, f[1], 9.5, 0, 5.4, ACCIAIO)
    # tre binari con traversine
    for z in (-4, 1, 6):
        for dz in (-.72, .72): m.d(-51, z + dz - .05, 51, z + dz + .05, .06, .2, ACCIAIO)
        for i in range(28): m.d(-50.6 + i * 3.75, z - 1.25, -50.2 + i * 3.75, z + 1.25, 0, .07, LEGNO_SCURO)
    for x, z in ((-34, -4), (-23, -4), (8, -4), (-10, 1), (30, 1), (-30, 6), (18, 6), (29, 6)): m.p('vagone', x, z, 90)
    # magazzino con banchina ferroviaria a quota 1,1
    m.b(-40, -30, 38, -10, 0, 1.1, CEMENTO); m.b(-40, -10, 38, -9.7, .75, 1.05, GIALLO)
    W = (-38, -30, 20, -15)
    m.stanza(W, 1.1, 6, MATTONI, {'S': [(-34, -30, 0, 3.2), (-22, -18, 0, 3.2), (-10, -6, 0, 3.2), (2, 6, 0, 3.2), (13, 15, 1, 2.6)], 'N': [(-28, -25, 0, 3), (-2, 1, 0, 3), (-16, -12, 2, 3.6), (8, 12, 2, 3.6)], 'O': [(-24, -21, 0, 3)], 'E': [(-24, -21, 0, 3)]}, t=.5)
    m.tetto(W, 6, CEMENTO); m.b(-40, -14.9, 22, -10.4, 5, 5.2, LAMIERA)
    for i in range(7): m.b(-39 + i * 10, -11, -38.75 + i * 10, -10.75, 1.1, 5, ACCIAIO)
    m.muro(-15.2, -29.5, -14.9, -15.5, 1.1, 6, MATTONI, [(-27, -24, 0, 3), (-20, -18, 0, 2.8)])
    for x, z, h in ((-33, -27, 1.4), (-31, -20, 1.4), (-24, -25, 2.8), (-21, -20, 1.4), (-9, -21, 1.4), (-4, -25, 2.8), (4, -21, 1.4), (10, -26, 1.4), (15, -19, 2.8)):
        m.b(x - 1, z - 1, x + 1, z + 1, 1.1, 1.1 + h, CASSA); m.p('bancale', x + 2.2, z, 0, 1.1)
    m.pp('scaffale', 'S', (-36, -29.2), (-34, -29.2), (-20, -29.2), (6, -29.2), (15, -29.2), (17, -29.2), y=1.1)
    m.scala(-27.5, -32.2, -25.5, -30, 0, 1.1, 'S', CEMENTO); m.scala(-1.5, -32.2, .5, -30, 0, 1.1, 'S', CEMENTO); m.rampa(38, -28, 43, -23, 0, 1.1, 'O', CEMENTO); m.rampa(-45, -18, -40, -13, 0, 1.1, 'E', CEMENTO)
    for x in (-12, 24): m.scala(x, -9.7, x + 3, -8.4, 0, 1.1, 'N', CEMENTO)
    # cabina di manovra a torre e sovrappasso sui binari
    m.stanza((26, -28, 35, -19), 1.1, 4.7, MATTONI, {'S': [(29, 31.4, 0, 2.6)], 'O': [(-25, -23, 0, 2.6)], 'N': [(29, 32, 1, 2.6)]}, t=.4)
    m.solaio((26, -28, 35, -19), 4.7, 5, CEMENTO, [(32.2, -27, 34.6, -20.6)]); m.scala(32.2, -27, 34.6, -20.6, 1.1, 5, 'N', GRIGLIATO)
    m.stanza((26, -28, 35, -19), 5, 8, BIANCO, {'S': [(27, 29.4, 0, 2.6), (30.4, 34.4, .9, 2.6)], 'O': [(-27, -20, .9, 2.6)], 'E': [(-27, -20, .9, 2.6)], 'N': [(27, 34, .9, 2.6)]}, t=.25); m.tetto((26, -28, 35, -19), 8, LAMIERA, sporge=.6)
    m.p('scrivania', 28, -24, 'O', 5); m.p('server', 30, -27.1, 'S', 5)
    m.passerella(26.9, -19, 29.5, 13, 5, GRIGLIATO, 'OE', ACCIAIO, [(27.1, -9.9), (29.3, -9.9), (27.1, -1.4), (29.3, -1.4), (27.1, 12), (29.3, 12)])
    m.scala(26.9, 13, 29.5, 21, 0, 5, 'N', GRIGLIATO, ACCIAIO)
    # piazzale container: file sfalsate su due livelli e gru a portale
    for x, z, v, mat, y in ((-44, 14, 'x', CONT_BLU, 0), (-36, 14, 'x', CONT_ROSSO, 0), (-40, 14, 'x', RUGGINE, 2.6), (-24, 14, 'x', CONT_BLU, 0), (-14, 14, 'x', CONT_ROSSO, 0), (8, 14, 'x', CONT_BLU, 0), (15, 14, 'x', RUGGINE, 0), (10, 14, 'x', CONT_ROSSO, 2.6),
                            (-40, 24, 'x', CONT_ROSSO, 0), (-40, 26.5, 'x', CONT_BLU, 0), (-26, 24, 'z', RUGGINE, 0), (-16, 23, 'x', CONT_BLU, 0), (-16, 25.5, 'x', CONT_BLU, 0), (-16, 23, 'x', CONT_ROSSO, 2.6), (2, 24, 'z', CONT_ROSSO, 0), (12, 25, 'x', CONT_BLU, 0), (36, 22, 'z', RUGGINE, 0),
                            (-42, 36, 'z', CONT_BLU, 0), (-34, 40, 'x', RUGGINE, 0), (-20, 36, 'x', CONT_ROSSO, 0), (-6, 38, 'z', CONT_BLU, 0), (2, 37, 'x', RUGGINE, 0), (2, 39.5, 'x', CONT_ROSSO, 0), (18, 36, 'z', CONT_BLU, 0), (28, 38, 'x', CONT_ROSSO, 0), (28, 38, 'x', CONT_BLU, 2.6)):
        m.container(x, z, v, mat, y)
    for x, z in ((-22, 21), (22, 33)):
        for dz in (-1.2, 1.2): m.b(x - .4, z + dz - .4, x + .4, z + dz + .4, 0, 10.4, GIALLO)
    m.cassa(-29, 17.4, 1.4)
    m.b(-23, 19, -21, 23, 10.4, 11.4, GIALLO); m.b(21, 31, 23, 35, 10.4, 11.4, GIALLO)
    m.pp('cassa', 0, (-28.6, 15.2), (-1.8, 24), (4, 33), (19.6, 27), (34.8, 36.6), (-29, 25)); m.p('furgone', -6, -38, 90); m.p('furgone', 8, -42, 90); m.p('furgone', 40, 42, 150); m.palazzo((-42, -44, -30, -38), 4, BIANCO, finestre='SE', porta=('S', -36)); m.scala(-29.75, -43.4, -22.75, -41, 0, 4, 'O', CEMENTO, CEMENTO); m.palazzo((24, -43, 38, -36), 4, MATTONI, finestre='SO', porta=('S', 34)); m.scala(16.75, -40, 23.75, -37.6, 0, 4, 'E', CEMENTO, CEMENTO)
    m.pp('new_jersey', 'S', (-20, -34), (16, -33), (44, 16)); m.pp('barile', 0, (-43, -30), (-42.2, -30.6), (44, -6), (42, 24), (-1.6, 33)); m.pp('lampione', 0, (-44, 21.4), (0, 21), (40, 32), (-16, -44), (20, -45)); m.pp('cartello', 'S', (-13, 9.6), (25, 9.6)); m.pp('bidone', 0, (22, -16), (-39.4, -16), y=1.1)
    m.auto = 12
    m.oggetti(vita=[(-26, -18, 1.1), (0, 9), (32, 34)], scudo=[(28.2, 0, 5), (-12, 31)],
              munizioni=[(-6, -28, 1.1), (30, -22, 1.1), (8, -13, 1.1), (-36, -41, 4), (32, -40, 4), (-44, 10), (43, 0), (-31, 32), (10, 32), (44, 28), (-24, 44)])
    return m


def osservatorio():
    m = Mappa('osservatorio', 51, 'notte')
    m.pavimento((-56, -56, 56, 56), GHIAIA, [(-46, 30, 0, 46, ERBA), (4, -46, 46, -30, ERBA), (-6, 20, 6, 48, LASTRICATO), (-6, -48, 6, -20, LASTRICATO), (-44, 8, -30, 26, PIASTRELLE), (30, -26, 44, -8, PIASTRELLE)])
    m.confine(48)
    for s in (-1, 1):   # creste rocciose
        for a, b, h in ((-56, -30, 6), (-30, -6, 9), (-6, 24, 5), (24, 56, 8)):
            z0, z1 = sorted((s * 48, s * 56)); x0, x1 = sorted((s * a, s * b)); m.b(x0, z0, x1, z1, 0, h, ROCCIA); m.pp('albero', 0, ((x0 + x1) / 2, s * 51), (x0 + 5, s * 53), y=h)
        for a, b, h in ((-48, -18, 7.4), (-18, 10, 5.4), (10, 48, 8.6)):
            x0, x1 = sorted((s * 48, s * 56)); z0, z1 = sorted((s * a, s * b)); m.b(x0, z0, x1, z1, 0, h, ROCCIA); m.pp('albero', 90, (s * 51, (z0 + z1) / 2), (s * 53, z0 + 6), y=h)
    # tre terrazze concentriche; la cupola grande in cima
    T1, T2 = (-26, -20, 26, 20), (-17, -14, 17, 14)
    m.b(*T1, 0, 1.6, PIETRA); m.b(-26.3, -20.3, 26.3, 20.3, 1.6, 1.8, LASTRICATO)
    m.b(*T2, 1.8, 3.4, PIETRA); m.b(-17.3, -14.3, 17.3, 14.3, 3.4, 3.6, LASTRICATO)
    for s in (-1, 1):
        n, e = ('S', 'N') if s < 0 else ('N', 'S'), ('E', 'O') if s < 0 else ('O', 'E')
        def z(a, b): return sorted((s * a, s * b))
        a, b = z(20.35, 24); m.scala(-3, a, 3, b, 0, 1.8, n[0], PIETRA); m.scala(16, a, 20, b, 0, 1.8, n[0], PIETRA) if s > 0 else m.scala(-20, a, -16, b, 0, 1.8, n[0], PIETRA)
        a, b = z(14.35, 17.6); m.scala(-3, a, 3, b, 1.8, 3.6, n[0], PIETRA); m.scala(-15, a, -11, b, 1.8, 3.6, n[0], PIETRA) if s > 0 else m.scala(11, a, 15, b, 1.8, 3.6, n[0], PIETRA)
        a, b = z(26.35, 32); m.rampa(a, -3, b, 3, 0, 1.8, e[0], LASTRICATO)
        a, b = z(17.35, 21); m.scala(a, -2, b, 2, 1.8, 3.6, e[0], PIETRA)
        k = s * 26.15; m.muro(k - .15, -20, k + .15, 20, 1.8, 2.7, PIETRA, [(-20, -14, 0, .9), (-3.2, 3.2, 0, .9), (9, 13, 0, .9)])
        k = s * 20.15; m.muro(-26, k - .15, 26, k + .15, 1.8, 2.7, PIETRA, [(-20.2, -15.8, 0, .9), (-3.2, 3.2, 0, .9), (15.8, 20.2, 0, .9)])
    # rotonda a pianta ottagonale approssimata: anello di muri con quattro ingressi, balconata interna, cupola a gradoni
    P = [(-1.6, 1.6, 0, 2.8)]
    m.muro(-6, -10, 6, -9.2, 3.6, 8, BIANCO, P, telaio=PIETRA); m.muro(-6, 9.2, 6, 10, 3.6, 8, BIANCO, P, telaio=PIETRA); m.muro(-10, -6, -9.2, 6, 3.6, 8, BIANCO, P, telaio=PIETRA); m.muro(9.2, -6, 10, 6, 3.6, 8, BIANCO, P, telaio=PIETRA)
    for sx in (-1, 1):
        for sz in (-1, 1):
            for a, b in ((6, 7.4), (7.4, 8.8), (8.8, 9.2)):
                x0, x1 = sorted((sx * a, sx * b)); lim = {6: 9.2, 7.4: 8, 8.8: 6.8}[a]; z0, z1 = sorted((sz * (lim - 1.2 if a > 6 else 7.9), sz * lim))
                m.b(x0, z0, x1, z1, 3.6, 8, BIANCO)
    for r, a, b, mat in ((10.4, 8, 8.5, PIETRA), (9, 8.5, 10, LAMIERA), (7.4, 10, 11.4, LAMIERA), (5.2, 11.4, 12.6, LAMIERA), (2.8, 12.6, 13.4, LAMIERA)):
        m.b(-r, -r * .7, r, r * .7, a, b, mat)
        for s in (-1, 1): z0, z1 = sorted((s * r * .7, s * r)); m.b(-r * .7, z0, r * .7, z1, a, b, mat)
    m.b(-1.5, -1.5, 1.5, 1.5, 3.6, 4.6, CEMENTO); m.b(-.8, -2.6, .8, 2.2, 4.6, 6.2, ACCIAIO); m.b(-.5, 2.2, .5, 4.4, 5.2, 6.2, BIANCO)
    m.pp('scrivania', 'E', (-6.4, -3.8), (-6.4, 3.8), y=3.6); m.pp('server', 'S', (4, -8.3), (4.8, -8.3), (-4, -8.3), y=3.6); m.pp('sedia', 'O', (-5.2, -3.8), (-5.2, 3.8), y=3.6)
    # foresteria a sud-ovest e laboratorio a nord-est: due piani con tetti collegati alle terrazze
    for s, mat in ((1, MATTONI), (-1, BEIGE)):
        x0, x1 = sorted((s * -44, s * -30)); z0, z1 = sorted((s * 8, s * 26)); cz = (z0 + z1) / 2; e, o, n, q = ('E', 'O', 'N', 'S') if s > 0 else ('O', 'E', 'S', 'N')
        m.stanza((x0, z0, x1, z1), 0, 3.6, mat, {e: [(cz - 5, cz - 2.6, 0, 2.6), (cz + 2, cz + 4, 1, 2.5)], o: [(cz - 1.2, cz + 1.2, 0, 2.6)], n: [(x0 + 5.8, x0 + 8.2, 0, 2.6)], q: [(x0 + 6, x0 + 8.4, 0, 2.6)]}, telaio=PIETRA)
        m.muro(x0 + .4, cz + .4, x1 - .4, cz + .6, 0, 3.6, CARTONGESSO, [(x0 + 6, x0 + 8.4, 0, 2.6)])
        m.tetto((x0, z0, x1, z1), 3.6, CEMENTO, parapetto=mat, varchi={e: [(s * 9.6, s * 12.4) if s > 0 else (-12.4, -9.6)], q: [(x0 + 1, x0 + 4)]})
        m.scala(*((-32.5 + 2.85, 9.7, -26.35 - .01, 12.3) if s > 0 else (26.36, -12.3, 29.65, -9.7)), 1.8, 3.9, 'O' if s > 0 else 'E', GRIGLIATO)
        z2, z3 = (z1 + .35, z1 + 8) if s > 0 else (z0 - 8, z0 - .35); m.scala(x0 + 1.2, z2, x0 + 3.8, z3, 0, 3.9, 'N' if s > 0 else 'S', PIETRA, PIETRA)
        m.pp('letto', 'E', (x0 + 2, z0 + 2.2), (x0 + 2, z0 + 4.4)); m.p('scrivania', x1 - 2.6, z1 - 1.4, 'N'); m.p('scaffale', x1 - 4, z0 + .8, 'S')
    # radiotelescopi: basamento, colonna, parabola a gradoni
    for x, z in ((-34, -34), (36, 34)):
        m.b(x - 4, z - 4, x + 4, z + 4, 0, 1, CEMENTO); m.b(x - 1, z - 1, x + 1, z + 1, 1, 5, ACCIAIO)
        for r, y in ((1.6, 5), (3, 5.6), (4.4, 6.2)): m.stanza((x - r, z - r, x + r, z + r), y, y + .6, BIANCO, t=1.4 if r > 2 else 1.5)
        m.b(x - .1, z - .1, x + .1, z + .1, 5.6, 9, ACCIAIO); m.scala(x - 1.5, z + 4, x + 1.5, z + 5.2, 0, 1, 'N', CEMENTO); m.scala(x - 1.5, z - 5.2, x + 1.5, z - 4, 0, 1, 'S', CEMENTO)
    # cupole minori, muretti e arredi
    for x, z in ((-20, 38), (20, -38)):
        m.palazzo((x - 4, z - 4, x + 4, z + 4), 3.6, BIANCO, finestre='', porta=('N' if z > 0 else 'S', x)); m.b(x - 3.4, z - 3.4, x + 3.4, z + 3.4, 3.6, 5, LAMIERA); m.b(x - 2.2, z - 2.2, x + 2.2, z + 2.2, 5, 6, LAMIERA)
        m.scala(*((x + 4.3, z - 1.3, x + 10.8, z + 1.3)), 0, 3.6, 'O', PIETRA, PIETRA)
    for x, z in ((-12, 27), (12, -27), (30, 4), (-32, -8), (24, 26), (-24, -26)): m.b(x - 3, z - .4, x + 3, z + .4, 0, 1.2, PIETRA)
    m.pp('lampione', 0, (-8, 24), (8, 24), (-8, -24), (8, -24), (30, -30), (-30, 30)); m.pp('panchina', 'S', (-20, 18), (20, 18), y=1.8); m.pp('panchina', 'N', (-20, -18), (20, -18), y=1.8); m.pp('albero', 0, (-40, 42), (-32, 36), (-10, 42), (12, -42), (32, -36), (42, -44), (-44, -14), (44, 14)); m.pp('auto', 'N', (16, 42), (20, 42), (-16, -42)); m.p('furgone', 40, 8, 160); m.pp('cassa', 0, (22, 8), (-22, -8), y=1.8); m.pp('cassa', 0, (-40, -20), (42, 22), (10, 34), (-10, -34)); m.pp('cespuglio', 0, (-28, 44), (6, 28), (28, -44), (-6, -28), (-44, 32))
    for x, z, v in ((-3.6, -9.2, 'S'), (3.6, -9.2, 'S'), (-3.6, 9.2, 'N'), (3.6, 9.2, 'N'), (-9.2, 3.6, 'E'), (9.2, -3.6, 'O')): m.p('lampada_muro', x, z, v, 6.2)
    m.p('lampada_muro', -43.6, 14, 'E', 2.4); m.p('lampada_muro', 43.6, -14, 'O', 2.4)
    m.auto = 12
    m.oggetti(vita=[(0, 30), (0, -30), (-22, 0, 1.8)], scudo=[(5, 0, 3.6), (36, 37, 1)],
              munizioni=[(-14, 0, 3.6), (14, 0, 3.6), (-37, 12), (37, -12), (-36, 20, 3.9), (36, -20, 3.9), (-34, -37, 1), (23, -16, 1.8), (-23, 16, 1.8), (-20, 44), (20, -44)])
    return m


def trincee():
    m = Mappa('trincee', 50, 'nuvoloso')
    H = 2.2
    # le trincee sono scavi a quota 0 in un pianoro a 2,2: due linee a zigzag, camminamenti, un varco nel mezzo
    nord = [(-44, -22, -24, -18.8), (-27.2, -18.8, -24, -12), (-27.2, -12, -4, -8.8), (-7.2, -22, -4, -12), (-7.2, -25.2, 16, -22), (12.8, -22, 16, -14), (12.8, -14, 44, -10.8),
            (-36, -44, -32.8, -22), (4, -44, 7.2, -25.2), (30, -40.8, 33.2, -14), (-32.8, -44, 4, -40.8), (7.2, -44, 33.2, -40.8), (-22, -36, -10, -28), (-17.6, -28, -14.4, -12), (-10, -34, 4, -31),
            (-44, -18.8, -40.8, 10.8), (-7.2, -8.8, -4, 1.6),
            (-22, -8.8, -18.8, -4), (20, -19, 23.2, -14), (-32.8, -30, -27, -27), (36, -10.8, 39.2, -5), (-40.8, -44, -36, -40.8)]
    scavi = nord + [(-c, -d, -a, -b) for a, b, c, d in nord] + [(-4, -1.6, 4, 1.6)]
    crateri = [(-34, -8, -28, -3), (28, 3, 34, 8), (8, -7, 14, -2), (-14, 2, -8, 7), (-20, 24, -15, 28), (14, -34, 19, -29)]
    m.pavimento((-56, -56, 56, 56), TERRA)
    m.pavimento((-47, -47, 47, 47), TERRA, [(*r, None) for r in scavi + crateri], y=H - .25, spessore=H - .25)
    m.pavimento((-47, -47, 47, 47), ERBA, [(*r, None) for r in scavi + crateri], y=H, spessore=.25)
    for a, b, c, d in crateri:   # crateri: fondo a 1,1 con un gradone tutto attorno
        m.b(a, b, c, d, 0, 1.05, TERRA); m.b(a, b, c, b + 1, 1.05, 1.65, TERRA); m.b(a, d - 1, c, d, 1.05, 1.65, TERRA)
    m.confine(47.5)
    for i, (a, b, c, d) in enumerate(((-56, -56, 56, -47), (-56, 47, 56, 56), (-56, -47, -47, 47), (47, -47, 56, 47))): m.b(a, b, c, d, 0, 6 + i * .5, ROCCIA)
    for k in (-38, -22, -5, 12, 27, 41): m.p('albero', k, -50, k, 6); m.p('albero', k - 4, 50, k, 6.5); m.p('albero', -50, k, k, 7); m.p('albero', 50, k - 3, k, 7.5)
    for s in (1, -1):
        def R(a, b, c, d): return (a, b, c, d) if s > 0 else (-c, -d, -a, -b)
        V = lambda v: v if s > 0 else {'N': 'S', 'S': 'N', 'O': 'E', 'E': 'O'}[v]
        def P(n, x, z, v=0, y=0): m.p(n, s * x, s * z, (V(v) if isinstance(v, str) else v), y)
        # uscite a rampa verso il pianoro
        for r, v in (((-22, -8.8, -18.8, -4), 'S'), ((20, -19, 23.2, -14), 'N'), ((-32.8, -30, -27, -27), 'E'), ((36, -10.8, 39.2, -5), 'S'), ((-40.8, -44, -36, -40.8), 'O')): m.rampa(*R(*r), 0, H, V(v), ASSI)
        # ricovero interrato con copertura di cemento e feritoie
        m.stanza(R(-23, -37, -9, -27), H, 3.1, CEMENTO, {V('S'): [(s * -16 - 3, s * -16 + 3, .15, .6)], V('N'): [(s * -16 - 3, s * -16 + 3, .15, .6)]}, t=1); m.b(*R(-23.4, -37.4, -8.6, -26.6), 3.1, 3.7, CEMENTO); m.b(*R(-21, -35, -11, -29), 3.7, 4.1, ERBA)
        m.pilastri((s * -19, s * -13), (s * -32,), 0, 3.1, LEGNO_SCURO, .35)
        m.scala(*R(-8.25, -35, -5.25, -31.6), H, 3.7, V('O'), PIETRA)
        P('letto', -20.8, -30, 'N'); P('scrivania', -16, -35, 'S'); P('cassa_militare', -11.2, -35, 'S'); P('cassa_militare', -11.2, -34, 'S'); P('armadietto', -21.6, -34, 'E')
        # rivestimento di tavole e passerelle sul fondo
        for a, b, c, d in ((-44, -18.86, -27.3, -18.8), (-40.7, -22, -36.1, -21.94), (-24, -12, -17.7, -11.94), (-14.3, -12, -7.3, -11.94), (-3.9, -25.2, 3.9, -25.14), (7.3, -25.2, 16, -25.14), (16.1, -14, 19.9, -13.94), (23.3, -14, 29.9, -13.94), (13, -10.86, 35.9, -10.8), (-18.7, -8.86, -7.3, -8.8)): m.d(*R(a, b, c, d), 0, 1.9, ASSI)
        for a, b, c, d in ((-40, -21, -28, -19.8), (-23, -11, -8, -9.8), (-3, -24.2, 12, -23), (17, -13, 30, -11.8), (4.9, -39, 6.3, -27)): m.b(*R(a, b, c, d), 0, .1, ASSI)
        # parapetti di sacchi, cavalli di frisia, casse
        for x, z in ((-38, -17.8), (-33, -17.8), (-23, -7.8), (-14, -7.8), (-10, -7.8), (0, -20.8), (6, -20.8), (20, -9.7), (26, -9.7), (31, -9.7)): P('sacchi_sabbia', x, z, 'S', H)
        for x, z in ((-36, -1), (-16, -1.5), (17, -3), (24, -4)):
            m.b(*R(x - 2, z - .08, x + 2, z + .08), H + .7, H + .86, LEGNO_SCURO)
            for q in (-1.6, 1.4): m.b(*R(x + q, z - .7, x + q + .15, z + .7), H, H + .7, LEGNO_SCURO)
        P('cassa', -24.75, -17); P('cassa_militare', -5.6, -20, 90); P('barile', 14.2, -21); P('barile', 31.6, -30); P('cassa', -26, -43.2); P('cassa', 20, -43.2); P('cassa_militare', -43, 4, 90)
        # postazione in superficie, casa diroccata, tronchi
        q = R(22, -38, 28, -24)
        m.stanza(q, H, 5, MATTONI, {V('S'): [(s * 25 - 1.2, s * 25 + 1.2, 0, 2.6)], V('O'): [tuple(sorted((s * -36, s * -33.6))) + (0, 2.6), tuple(sorted((s * -30, s * -27))) + (.9, 2.8)], V('E'): [tuple(sorted((s * -30, s * -27.6))) + (0, 2.6)], V('N'): [(s * 25 - 1.4, s * 25 + 1.4, .9, 2.8)]})
        m.b(*R(22, -38, 28, -31), 5, 5.3, ASSI); m.b(*R(22, -38, 22.4, -33), 5.3, 7.4, MATTONI); m.b(*R(22.4, -38, 28, -37.6), 5.3, 6.6, MATTONI)
        m.scala(*R(25.6, -30.98, 27.58, -25.4), H, 5.3, V('N'), ASSI)
        for x, z in ((38, -30), (42, -20), (-40, -30), (-25, -44.5), (-2, -4), (38, 0)): m.b(*R(x - .3, z - .3, x + .3, z + .3), H, H + 2.6 + (x % 3) * .5, LEGNO_SCURO)
        m.b(*R(34, -44, 45, -42), H, H + 1.2, ROCCIA); m.b(*R(-46, -40, -42, -32), H, H + 1.4, ROCCIA)
        P('cespuglio', 40, -36, 0, H); P('cespuglio', -22, -24, 0, H); P('auto', 40, -25.4, 60, H)
    m.b(-2.6, -1.9, 2.6, 1.9, H, H + .15, ASSI)
    for s in (1, -1): m.p('lampada_muro', s * -22, s * -31.6, 'E' if s > 0 else 'O', 2.36)
    m.auto, m.spawn_alto = 12, 2.3
    m.oggetti(vita=[(0, 0), (-16, -31), (16, 31)], scudo=[(25, -34, 5.3), (-25, 34, 5.3)],
              munizioni=[(-42, -20), (42, 20), (-34, -40), (34, 40), (14, -24), (-14, 24), (-20, -2, 2.2), (20, 2, 2.2), (-42.4, 0), (42.4, 0), (5.6, -36), (-5.6, 36)])
    return m


def cisterna():
    m = Mappa('cisterna', 50, 'interno')
    F = -1.2
    vasche = [(-23, -36, -13, 36), (13, -36, 23, 36), (-13, -5, 13, 5), (-9, -36, 9, -22), (-9, 22, 9, 36)]
    m.pavimento((-56, -56, 56, 56), LASTRICATO, [(*r, None) for r in vasche], spessore=2.2)
    for r in vasche:
        m.b(*r, F - 1, F, PIASTRELLE); m.d(*r, F + .5, F + .52, VETRO)
    m.confine(47.4)
    # involucro: muri a blocchi, volta piana con travi e lucernari
    for a, b, c, d in ((-56, -56, 56, -47.5), (-56, 47.5, 56, 56), (-56, -47.5, -47.5, 47.5), (47.5, -47.5, 56, 47.5)): m.b(a, b, c, d, 0, 9, ARENARIA)
    X = (-34, -26, -10, 10, 26, 34); Z = (-39, -29, -19, -9, 9, 19, 29, 39)
    m.pilastri(X, Z, 0, 8.2, PIETRA, .9, MARMO)
    for z in Z: m.b(-47.5, z - .4, 47.5, z + .4, 8.2, 9, MATTONI)
    m.pavimento((-56, -56, 56, 56), MATTONI, [(x - 2.5, z - 2, x + 2.5, z + 2, None) for x in (-18, 0, 18) for z in (-24, 0, 24)] + [(x - 1.5, z - 1.5, x + 1.5, z + 1.5, None) for x in (-42, 42) for z in (-14, 14)], y=9.5, spessore=.5)
    # galleria superiore sul perimetro, ad archi verso la sala
    G, q = 41.5, 4.6
    for s in (-1, 1):
        z0, z1 = sorted((s * G, s * (G + .8)))
        m.arcata(-G, z0, G, z1, 0, q - .4, ARENARIA, [(-39 + i * 10.4, -39 + i * 10.4 + 5) for i in range(8)], 3.6)
        a, b = sorted((s * G, s * 47.5)); m.b(-47.5, a, 47.5, b, q - .4, q, LASTRICATO)
        m.arcata(z0, -G, z1, G, 0, q - .4, ARENARIA, [(-37 + i * 11.5, -37 + i * 11.5 + 5) for i in range(7)], 3.6)
        m.b(a, -G, b, G, q - .4, q, LASTRICATO)
        m.muro(-G, min(s * G, s * (G + .25)), G, max(s * G, s * (G + .25)), q, q + .95, ARENARIA, [(-1.4, 1.4, 0, .95), (s * 30 - 1.4, s * 30 + 1.4, 0, .95)])
        m.muro(min(s * G, s * (G + .25)), -G + .25, max(s * G, s * (G + .25)), G - .25, q, q + .95, ARENARIA, [(-1.4, 1.4, 0, .95), (-s * 24 - 1.4, -s * 24 + 1.4, 0, .95)])
        # scale: in angolo e a meta' dei lati lunghi
        a, b = sorted((s * 32, s * G)); m.scala(s * 30 - 1.3, a, s * 30 + 1.3, b, 0, q, 'N' if s < 0 else 'S', PIETRA, ARENARIA)
        z0, z1 = sorted((-s * 25.3, -s * 22.7)); x0, x1 = sorted((s * 33, s * G)); m.scala(x0, z0, x1, z1, 0, q, 'E' if s > 0 else 'O', PIETRA, ARENARIA)
        # ponte alto fino all'isola centrale
        a, b = sorted((s * 7, s * G)); m.passerella(-1.3, a, 1.3, b, q, GRIGLIATO, 'OE', ACCIAIO)
        for z in (14, 38): m.b(-1.2, s * z - .2, 1.2, s * z + .2, 0, q - .45, PIETRA)
        m.b(-1.2, s * 28 - .2, 1.2, s * 28 + .2, F, q - .45, PIETRA)
        a, b = sorted((s * 7, s * G)); m.passerella(a, -1.3, b, 1.3, q, GRIGLIATO, 'NS', ACCIAIO)
        for x in (18, 30): m.b(s * x - .2, -1.2, s * x + .2, 1.2, F if x == 18 else 0, q - .45, PIETRA)
        # ponticelli di pietra sulle vasche lunghe e gradini nell'acqua
        a, b = sorted((s * 13, s * 23))
        for z in (-24, 14): m.b(a, z * s - 1.4, b, z * s + 1.4, -.35, 0, PIETRA)
        for x, z, v in ((13, 7, 'O'), (13, -34, 'O'), (20.6, -12, 'E'), (20.6, 30, 'E')):
            x0, x1 = sorted((s * x, s * (x + 2.4))); z0, z1 = sorted((s * z, s * (z + 2.4))); m.scala(x0, z0, x1, z1, F, 0, v if s > 0 else {'O': 'E', 'E': 'O'}[v], PIETRA)
        a, b = sorted((s * 22, s * 24.4)); m.scala(-9, a, -5, b, F, 0, 'N' if s > 0 else 'S', PIETRA)
    # isola centrale: tempietto delle pompe con tetto collegato ai ponti
    m.b(-7, -5, 7, 5, F, 0, PIETRA); m.stanza((-6, -4.6, 6, 4.6), 0, q - .4, MATTONI, {'N': [(-1.4, 1.4, 0, 2.7)], 'S': [(-1.4, 1.4, 0, 2.7)], 'O': [(-1.4, 1.4, 0, 2.7)], 'E': [(-1.4, 1.4, 0, 2.7)]}, telaio=PIETRA)
    m.b(-7, -7, 7, 7, q - .4, q, PIETRA); m.b(-2, -2, 2, 2, q, q + 1.2, MARMO); m.b(-.8, -.8, .8, .8, q + 1.2, 8.2, MARMO)
    m.b(-4.6, 2.2, -2.4, 4, 0, 1.5, ACCIAIO); m.b(2.4, -4, 4.6, -2.2, 0, 1.5, ACCIAIO)
    # casse, barche in secca, cancelli e quadri: segni di chi ci lavora
    for x, z in ((-30, -34), (30, 34), (30, -14), (-30, 14), (4, 13), (-4, -13)): m.b(x - 2, z - .5, x + 2, z + .5, 0, 1.2, PIETRA)
    for x, z in ((-28, 24), (28, -24)): m.b(x - 1, z - 2.6, x + 1, z + 2.6, 0, .9, ASSI); m.b(x - .7, z - 2.2, x + .7, z + 2.2, .9, 1, LEGNO_SCURO)
    m.pp('cassa', 0, (-31, -4), (31, 4), (-44, -30), (44, 30), (10.5, 38.6), (-10.5, -38.6), (-45, 45), (45, -45)); m.pp('barile', 0, (-32.4, -4.8), (32.4, 5), (-44, -28.6), (44, 28.4), (-11.5, 38), (11.4, -38)); m.pp('cassa_militare', 'S', (-38, 10), (38, -10)); m.pp('bidone', 0, (-29, 38), (29, -38)); m.pp('sacchi_sabbia', 'E', (-11, 12), (11, -12), (-29, -8), (29, 8))
    m.pp('lampada_muro', 'S', *((x, -47.5) for x in (-40, -20, 0, 20, 40)), y=2.6); m.pp('lampada_muro', 'N', *((x, 47.5) for x in (-40, -20, 0, 20, 40)), y=2.6); m.pp('lampada_muro', 'E', *((-47.5, z) for z in (-30, -10, 10, 30)), y=2.6); m.pp('lampada_muro', 'O', *((47.5, z) for z in (-30, -10, 10, 30)), y=2.6)
    m.pp('quadro_elettrico', 'O', (47.5, -5), (47.5, -6), y=.8); m.pp('scaffale', 'S', (-32, -47.2), (-30, -47.2), (30, -47.2)); m.pp('scaffale', 'N', (32, 47.2), (30, 47.2), (-30, 47.2)); m.pp('tubo', 'S', (-3, -47.5), (3, -47.5)); m.pp('tubo', 'N', (-3, 47.5), (3, 47.5))
    m.auto = 12
    m.oggetti(vita=[(0, -15), (0, 15), (-44, 0, 4.6)], scudo=[(4, 4, 4.6), (0, 0)],
              munizioni=[(-18, -10, -1.2), (18, 10, -1.2), (0, -25, -1.2), (0, 25, -1.2), (-30, -44, 4.6), (30, 44, 4.6), (44, -20, 4.6), (-44, 20, 4.6), (-28, 0), (28, 0), (36, -36), (-36, 36)])
    return m


MAPPE = {f.__name__.replace('_', '-'): f for f in (cantiere, fonderia, ghiacciaia, scalo_merci, osservatorio, trincee, cisterna)}
