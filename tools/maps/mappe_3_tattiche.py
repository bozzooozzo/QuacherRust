"""Mappe competitive (tre corridoi) e CQB (interni)."""
from kit import *


def distretto_competitiva():
    m = Mappa('distretto-competitiva', 54, 'giorno')
    # tre corridoi ovest-est: via dei negozi (nord), piazza col sottopasso (centro), autorimessa (sud); simmetria di 180 gradi
    U = (-9, -5, 9, 5)
    m.pavimento((-56, -56, 56, 56), CEMENTO, [(*U, None), (-26, -46, 40, -31, ASFALTO), (-40, 31, 26, 46, ASFALTO), (-32, -8, 32, 8, LASTRICATO), (*U, None)], spessore=3.4)
    m.b(*U, -3.4, -2.4, CEMENTO_SPORCO)
    m.confine(53)
    m.quinta('N', -56, -20, 47, 11, MATTONI, piani=3); m.quinta('N', -20, 12, 46, 8, BEIGE, piani=2, porta=('S', -4)); m.quinta('N', 12, 56, 47, 12, BIANCO, piani=3)
    m.quinta('S', -56, -12, 47, 12, BIANCO, piani=3); m.quinta('S', -12, 20, 46, 8, AZZURRO, piani=2, porta=('N', 4)); m.quinta('S', 20, 56, 47, 11, MATTONI, piani=3)
    m.quinta('O', -47, 47, 53, 9, BEIGE, piani=2, porta=('E', 0)); m.quinta('E', -47, 47, 53, 9, MATTONI, piani=2, porta=('O', 0))
    for s in (-1, 1):
        def R(a, b, c, d): return (a, b, c, d) if s < 0 else (-c, -d, -a, -b)
        V = lambda v: v if s < 0 else {'N': 'S', 'S': 'N', 'O': 'E', 'E': 'O'}[v]
        def A(l): return [(a, b, c, d) if s < 0 else (-b, -a, c, d) for a, b, c, d in l]
        def P(n, x, z, v=0, y=0): m.p(n, -s * x, -s * z, V(v) if isinstance(v, str) else v + (0 if s < 0 else 180), y)
        muro, altro = (MATTONI, BIANCO) if s < 0 else (BIANCO, MATTONI)
        # base: cortile chiuso da muri con tre uscite (portico nord, arco centrale, porta sud)
        m.muro(*R(-38, -46, -37.2, 46), 0, 5, altro, A([(-42, -36, 0, 3.2), (-24, -20.5, 0, 2.8), (-3, 3, 0, 3.4), (18, 21, 0, 2.8), (35, 40, 0, 3.2)]))
        m.b(*R(-38.2, -46, -37, 46), 5, 5.3, CEMENTO)
        m.b(*R(-46, -5, -44, -1), 0, 1.2, CEMENTO); m.b(*R(-46, 1.4, -44, 5), 0, 1.2, CEMENTO)
        P('furgone', -48, -20, 10); P('auto', -47, 24, 'S'); P('cassa', -42, -12); P('cassa', -42, 12); P('panchina', -52, 8, 'E'); P('lampione', -44, -30); P('albero', -48, -36); P('albero', -48, 38); P('cassonetto', -51.8, -6, 'E')
        # isolato nord-ovest: palazzina attraversabile a due piani tra via e piazza
        B = R(-30, -30, -12, -9)
        m.stanza(B, 0, 3.8, muro, {V('O'): A([(-24, -20.5, 0, 2.8)]), V('N'): A([(-19, -16.4, 0, 2.7), (-27, -24, 1, 2.6)]), V('S'): A([(-20, -17.4, 0, 2.7), (-28, -25, 1, 2.6)]), V('E'): A([(-16, -13.4, 0, 2.7)])}, telaio=PIETRA)
        m.muro(*R(-29.6, -19.6, -12.4, -19.4), 0, 3.8, CARTONGESSO, A([(-24, -22, 0, 2.6), (-15.6, -13.4, 0, 2.6)]))
        m.solaio(B, 3.8, 4.1, PIASTRELLE, [R(-29.4, -18.6, -27, -10.6)]); m.scala(*R(-29.4, -18.6, -27, -10.6), 0, 4.1, V('N'), CEMENTO)
        m.stanza(B, 4.1, 7.6, muro, {V('S'): A([(-24, -20, .9, 2.5), (-17, -14, .9, 2.5)]), V('N'): A([(-26, -23, .9, 2.5), (-18, -15, .9, 2.5)]), V('E'): A([(-26, -23.4, 0, 2.7)])}, telaio=PIETRA); m.tetto(B, 7.6, CEMENTO)
        m.passerella(*R(-12, -26, -6, -23.4), 4.1, GRIGLIATO, 'NS'); m.scala(*R(-6, -26, 2, -23.4), 0, 4.1, V('O'), GRIGLIATO, CEMENTO_SPORCO)
        P('scrivania', -24, -28, 'S'); P('divano', -14, -21, 'N'); P('scaffale', -29.2, -26, 'E'); P('letto', -14, -17, 'S', 4.1); P('scrivania', -22, -11.4, 'N', 4.1); P('scaffale', -20, -20.4, 'S', 4.1)
        # isolato nord-est: negozi con vicolo di collegamento e strettoia
        C = R(6, -30, 24, -9)
        m.stanza(C, 0, 4, altro, {V('O'): A([(-22, -19, 0, 2.8)]), V('N'): A([(9, 13, 0, 2.8), (17, 21, .8, 2.8)]), V('S'): A([(18, 20.6, 0, 2.7)]), V('E'): A([(-26, -23.4, 0, 2.7), (-15, -12, .9, 2.6)])}, telaio=ACCIAIO)
        m.muro(*R(6.4, -18.2, 23.6, -18), 0, 4, CARTONGESSO, A([(9, 11, 0, 2.6), (18, 20.4, 0, 2.6)])); m.tetto(C, 4, CEMENTO, parapetto=altro)
        m.b(*R(26, -28, 34, -24), 0, 3, altro); m.b(*R(28, -20, 31, -10), 0, 3.2, altro); m.b(*R(28.3, -19.7, 30.7, -10.3), 3.2, 3.4, TEGOLE)
        P('banco_mercato', 14, -26, 'N'); P('scaffale', 9, -29.2, 'S'); P('scaffale', 22.8, -28, 'O'); P('bancale', 14, -14); P('cassa', 14, -14, 0, .15); P('cassa', 8, -11)
        for x in (11, 19): m.su_parete('tenda_sole', C, V('N'), -s * x, 2.1 if x == 11 else 2.3)
        # via nord: ripari alternati
        P('auto', -26, -36, 'E'); P('furgone', -8, -43, 'E'); P('auto', 8, -34.6, 'E'); P('new_jersey', 0, -38, 'E'); P('new_jersey', 0, -40.5, 'E'); P('auto', 24, -42.6, 'E'); P('cassonetto', 17, -31.6, 'N'); P('lampione', -14, -31.5); P('lampione', 28, -31.5); P('cassa', 32, -38); P('sacchi_sabbia', -18, -40, 'E')
        for x in range(4): m.d(*R(-22 + x * 14, -38.6, -18 + x * 14, -38.4), 0, .02, BIANCO)
        # piazza centrale: sottopasso con rampe, muretti, edicola
        m.scala(*R(-9, -1.6, -4.9, 1.6), -2.4, 0, V('O'), CEMENTO)
        m.rampa(*R(2.4, -5, 9, -2.4), -2.4, 0, V('E'), CEMENTO_SPORCO)
        m.muro(*R(-9.4, -5.4, 9.4, -5), 0, 1.1, CEMENTO, A([(-3, 1, 0, 1.1)])); m.b(*R(-9.4, 1.6, -9, 5), 0, 1.1, CEMENTO) ; m.b(*R(-9.4, -5, -9, -1.6), 0, 1.1, CEMENTO) if s < 0 else None
        m.vasca(R(-24, -3, -18, 3), 0, .9, PIETRA, dentro=(TERRA, .7)); P('albero', -21, 0, 0, .7); P('panchina', -21, -4, 'N'); P('cespuglio', -22.8, 1.6, 0, .7)
        m.palazzo(R(-15, 4.6, -12, 7.6), 2.8, VERDE, finestre=V('N'), passo=1.7); P('cartello', -11, -7); P('lampione', -29, -6)
    m.b(-3.5, -5, 3.5, 5, -.3, 0, LASTRICATO); m.pilastri((0,), (-3, 3), -2.4, -.3, CEMENTO, .6)
    m.squadre = True
    for s in (-1, 1): m.s(*((s * x, s * z) for x, z in ((49, -6), (49.5, 0), (49, 6), (43, -3.4), (43, 7), (48, 14))))
    m.oggetti(vita=[(0, 1.6, -2.4), (-22, -24, 4.1), (22, 24, 4.1)], scudo=[(0, -43.8), (0, 43.8)],
              munizioni=[(-46, -26), (46, 26), (-36, 22), (36, -22), (15, -22), (-15, 22), (-16, -36), (16, 36), (-28, 0), (28, 0)])
    return m


def terminale_competitiva():
    m = Mappa('terminale-competitiva', 54, 'nuvoloso')
    # aerostazione: salone partenze (nord), galleria negozi con soppalco (centro), piazzale bagagli (sud); specchiata est-ovest
    m.pavimento((-56, -56, 56, 56), CEMENTO, [(-34, -46, 34, -14, PIASTRELLE), (-34, -14, 34, 10, MARMO), (-34, 10, 34, 46, ASFALTO), (-52, -46, -34, 10, LASTRICATO), (34, -46, 52, 10, LASTRICATO)])
    m.confine(53)
    m.quinta('N', -56, 56, 46.5, 9.2, BIANCO, luci=False, fascia=ACCIAIO); m.quinta('S', -56, -20, 47, 8, LAMIERA, luci=False); m.quinta('S', -20, 20, 48, 11, LAMIERA, luci=False); m.quinta('S', 20, 56, 47, 8.4, LAMIERA, luci=False)
    m.quinta('O', -46.5, 47, 53, 10, CEMENTO, piani=3, porta=('E', 0, ACCIAIO)); m.quinta('E', -46.5, 47, 53, 10, CEMENTO, piani=3, porta=('O', 0, ACCIAIO))
    for z in (-39, -27): m.b(-34, z - .3, 34, z + .3, 7.4, 8, ACCIAIO)
    m.b(-34.4, -46.5, 34.4, -30, 8, 8.4, BIANCO); m.b(-34.4, -24, 34.4, -13.6, 8, 8.4, BIANCO); m.b(-34.4, -30, 34.4, -24, 8.1, 8.2, VETRO)
    m.pilastri((-24, -8, 8, 24), (-39, -27), 0, 7.4, BIANCO, .8, ACCIAIO)
    # muro tra salone e galleria, muro tra galleria e piazzale
    m.muro(-34, -14, 34, -13.6, 0, 8, BIANCO, [(-27, -23, 0, 3), (-14, -10, 1, 3), (-3, 3, 0, 3.2), (10, 14, 1, 3), (23, 27, 0, 3)], telaio=ACCIAIO)
    m.muro(-34, 9.6, 34, 10, 0, 5.6, BIANCO, [(-21, -17, 0, 3), (-8, -5, 1, 2.8), (5, 8, 1, 2.8), (17, 21, 0, 3)], telaio=ACCIAIO)
    m.b(-34, -13.6, 34, -5, 7.6, 7.9, BIANCO); m.b(-34, 1, 34, 9.6, 7.6, 7.9, BIANCO); m.b(-34, -5, 34, 1, 7.7, 7.8, VETRO)
    m.muro(-34, 9.6, 34, 10, 5.6, 7.6, BIANCO, [(-30, -4, .4, 1.6), (4, 30, .4, 1.6)], vetro=True)
    # soppalco centrale con due scale mobili ferme, vista sul salone
    m.b(-12, -13.6, 12, -6, 3.6, 4, CEMENTO); m.ringhiere((-12, -13.6, 12, -6), 4, 'S'); m.pilastri((-11, 11), (-6.6,), 0, 3.6, ACCIAIO, .5)
    m.b(-5, 2, 5, 7, 0, 3, AZZURRO); m.b(-5.3, 1.7, 5.3, 7.3, 3, 3.3, BIANCO)
    for s in (-1, 1):
        def R(a, b, c, d): return (a, b, c, d) if s < 0 else (-c, b, -a, d)
        V = lambda v: v if s < 0 or v in 'NS' else {'O': 'E', 'E': 'O'}[v]
        def P(n, x, z, v=0, y=0): m.p(n, -s * x, z, V(v) if isinstance(v, str) else (v if s < 0 else -v % 360), y)
        # facciata verso la base: tre ingressi
        m.muro(*R(-34.4, -46.5, -34, 10), 0, 8, BIANCO, [(-43, -38, 0, 3), (-31, -26, 1, 4), (-20, -16, 0, 3), (-5, 1, 0, 3.2)], telaio=ACCIAIO)
        m.muro(*R(-34.4, 10, -34, 47), 0, 4, LAMIERA, [(17, 22, 0, 3.4), (36, 41, 0, 3.4)])
        m.b(*R(-39, -6.5, -34.4, 2.5), 3.4, 3.7, BIANCO); m.pilastri((s * 38.4,), (-6, 2), 0, 3.4, ACCIAIO, .3)
        # base: marciapiede partenze con taxi e fioriere
        P('auto', -42, -30, 'S'); P('auto', -42, -23, 'S'); P('furgone', -47, 24, 'S'); P('new_jersey', -41, -8, 'E'); P('new_jersey', -41, 6, 'E'); P('panchina', -51.6, -14, 'E'); P('panchina', -51.6, 14, 'E'); P('lampione', -45, -16); P('lampione', -45, 18); P('cassa', -40, 30); P('cassa', -41.4, 31); P('vaso_pianta', -36, -12); P('vaso_pianta', -36, -24); P('cartello', -39, -36)
        m.b(*R(-46, 10, -44, 15), 0, 1.2, CEMENTO); m.b(*R(-46, -40, -44, -35), 0, 1.2, CEMENTO)
        # salone: banchi accettazione, nastri, varchi di controllo, sedute
        for x in (-29, -21, -13): m.b(*R(x, -44, x + 5, -43), 0, 1.1, AZZURRO); m.b(*R(x + 1, -45.8, x + 4, -45), 0, .5, GOMMA); m.d(*R(x, -46.3, x + 5, -46.2), 3, 4.2, ACCIAIO)
        for z in (-36.4, -33.2, -30): m.b(*R(-17.5, z, -14, z + .8), 0, 1.1, ACCIAIO)
        m.muro(*R(-16, -26, -15.7, -14), 0, 3, VETRO, [(-22, -18.5, 0, 2.7)]) ; P('panchina', -29, -34, 'S'); P('panchina', -26, -34, 'S'); P('panchina', -29, -22, 'N'); P('panchina', -26, -22, 'N'); P('vaso_pianta', -31.4, -22)
        m.b(*R(-7, -34, -3, -31), 0, 2.6, AZZURRO); P('panchina', -11, -20, 'E'); P('server', -13.4, -14.9, 'N')
        # galleria: negozi laterali, chioschi, scala mobile
        m.muro(*R(-28, 3.4, -14, 3.6), 0, 3.4, CARTONGESSO, sorted([(a, b, c, d) if s < 0 else (-b, -a, c, d) for a, b, c, d in ((-26, -23, 0, 2.7), (-19, -15.5, .8, 2.7))])); m.muro(*R(-28.2, 3.4, -28, 9.6), 0, 3.4, CARTONGESSO, [(6, 8, 0, 2.6)]); m.b(*R(-28.2, 3.2, -14, 9.6), 3.4, 3.6, BIANCO)
        m.muro(*R(-14, 3.4, -13.8, 9.6), 0, 3.4, CARTONGESSO, [(5.2, 7.6, 0, 2.6)])
        m.scala(*R(-20.4, -12.8, -12, -10.4), 0, 4, V('E'), ACCIAIO, GOMMA); m.b(*R(-27, -8, -23, -5.6), 0, 1.2, LEGNO_SCURO); P('scaffale', -26, 8.9, 'N'); P('scaffale', -22, 8.9, 'N'); P('vaso_pianta', -10, 0); P('panchina', -9, -3, 'S')
        # piazzale: carrelli, container, scala d'imbarco, nastro
        m.container(*(R(-30, 14, -23.9, 0)[0], 14), 'x', CONT_BLU if s < 0 else CONT_ROSSO); m.container(*(R(-14, 24, -11.56, 0)[0], 22), 'z', RUGGINE); m.container(*(R(-27, 30, -20.9, 0)[0], 30), 'x', CONT_ROSSO if s < 0 else CONT_BLU); m.container(*(R(-30, 42, -23.9, 0)[0], 42), 'x', BIANCO)
        P('furgone', -16, 40, 100); P('cassa', -20, 24); P('cassa', -20.4, 25.6); P('bancale', -30, 25); P('cassa_militare', -30, 25, 0, .15); P('barile', -9.4, 32); P('new_jersey', -8, 16, 'S'); P('sacchi_sabbia', -31, 36, 'S')
    m.b(-6, 26, 6, 32, 0, 1.2, CEMENTO); m.scala(-1.5, 23.9, 1.5, 26, 0, 1.2, 'S', CEMENTO); m.scala(-1.5, 32, 1.5, 34.1, 0, 1.2, 'N', CEMENTO); m.container(-3.05, 27.8, 'x', BIANCO, 1.2)
    for z in (13, 44): m.d(-32, z, 32, z + .2, 0, .02, GIALLO)
    m.squadre = True
    for s in (-1, 1): m.s(*((s * x, z) for x, z in ((49, -5), (49.5, 0), (49, 5), (45, -2.4), (45, 7.4), (47, -11))))
    m.oggetti(vita=[(0, -9, 4), (0, 13)], scudo=[(0, -24), (0, 40)],
              munizioni=[(-46, -30), (46, -30), (-46, 34), (46, 34), (-21, 6), (21, 6), (-12, -30), (12, -30), (-22, 26), (22, 26)])
    return m


def stazione_cqb():
    m = Mappa('stazione-cqb', 54, 'interno')
    # metropolitana: due banchine ai lati dei binari, mezzanino con tornelli sopra, locali tecnici alle estremita'
    F = -1.1
    m.pavimento((-38, -26, 38, 26), PIASTRELLE, [(-38, -4.5, 38, 4.5, None)], spessore=2.2); m.b(-38, -4.5, 38, 4.5, -2.2, F, GHIAIA)
    m.stanza((-38, -26, 38, 26), 0, 8, PIASTRELLE, {'O': [(-11.4, -8.2, 0, 2.8), (8.2, 11.4, 0, 2.8), (17, 19, 0, 2.6)], 'E': [(-11.4, -8.2, 0, 2.8), (8.2, 11.4, 0, 2.8), (-19, -17, 0, 2.6)],
        'N': [(-31, -29, 0, 2.6), (-7, -5, 0, 2.6), (13, 16, 0, 2.8), (31, 33, 0, 2.6)], 'S': [(-33, -31, 0, 2.6), (-16, -13, 0, 2.8), (12, 14, 0, 2.6), (29, 31, 0, 2.6)]}, t=.6); m.b(-38, -4.5, -37.4, 4.5, F, 0, PIASTRELLE); m.b(37.4, -4.5, 38, 4.5, F, 0, PIASTRELLE)
    m.b(-38, -26, 38, 26, 8, 8.5, CEMENTO)
    for z in (-2.2, 2.2):
        for dz in (-.72, .72): m.d(-37.4, z + dz - .05, 37.4, z + dz + .05, F + .06, F + .2, ACCIAIO)
        for i in range(20): m.d(-36.4 + i * 3.8, z - 1.25, -36 + i * 3.8, z + 1.25, F, F + .07, CEMENTO_SPORCO)
    for s in (-1, 1): a, b = sorted((s * 4.5, s * 5)); m.d(-37.4, a, 37.4, b, 0, .02, GIALLO)
    # muri che separano le banchine dai locali laterali e dalle gallerie
    for s in (-1, 1):
        def Z(a, b): return sorted((s * a, s * b))
        n, q = ('N', 'S') if s > 0 else ('S', 'N')
        a, b = Z(13, 13.4); m.muro(-37.4, a, 37.4, b, 0, 3.6, PIASTRELLE, [(-31, -28.6, 0, 2.7), (-13, -9, 0, 2.9), (9, 13, 0, 2.9), (28.6, 31, 0, 2.7)])
        m.pilastri((-22, -7.5, 7.5, 22), (s * 7.6,), 0, 3.6, MARMO, .8, ACCIAIO)
        # atrio basso con scale verso il mezzanino e due locali per lato
        a, b = Z(13.4, 25.4)
        for x in (-20, 20): m.muro(x - .15, a, x + .15, b, 0, 3.6, PIASTRELLE, [(s * 19.4 - 1.2, s * 19.4 + 1.2, 0, 2.7)])
        a, b = Z(20, 22.6); x0, x1 = (-9, -1) if s > 0 else (1, 9); m.scala(x0, a, x1, b, 0, 4, 'O' if s > 0 else 'E', PIETRA, PIETRA)
        a, b = Z(23.4, 25.4); m.b(-4, a, 4, b, 0, 2.8, CEMENTO)
    # mezzanino: ponte sopra i binari, anello ai lati, biglietteria e tornelli
    m.solaio((-37.4, -25.4, 37.4, 25.4), 3.6, 4, LASTRICATO, [(-37.4, -13, -8, 13), (8, -13, 37.4, 13), (-9, 20, -2.4, 22.6), (2.4, -22.6, 9, -20)])
    for s in (-1, 1):
        m.ringhiera(s * 7.95, -13, s * 7.95, 13, 4); a, b = sorted((s * 8, s * 37.4))
        m.ringhiera(a, -13.05, b, -13.05, 4); m.ringhiera(a, 13.05, b, 13.05, 4)
        a, b = sorted((s * 14, s * 30))
        z0, z1 = sorted((s * 17, s * 25.4)); m.stanza((a, z0, b, z1), 4, 7, BIANCO, {'N' if s > 0 else 'S': [(s * 18 - 1.2, s * 18 + 1.2, 0, 2.6), (s * 24 - 2.6, s * 24 + 2.6, .9, 2.4)], 'E': [(s * 21 - 1, s * 21 + 1, 0, 2.6)], 'O': [(s * 21 - 1, s * 21 + 1, 0, 2.6)]}, t=.25); m.b(a - .2, z0 - .2, b + .2, z1 + (.2 if s < 0 else 0), 7, 7.2, CONTROSOFFITTO)
        m.p('scrivania', s * 24, s * 19, 'N' if s > 0 else 'S', 4); m.p('scaffale', s * 28, s * 24.9, 'N' if s > 0 else 'S', 4)
        for i in range(5): m.b(-6.6 + i * 3, s * 14 - .9, -6.3 + i * 3, s * 14 + .9, 4, 5.05, ACCIAIO)
        m.muro(-37.4, *sorted((s * 16.4, s * 16.7))[:1], -14, sorted((s * 16.4, s * 16.7))[1], 4, 6.6, PIASTRELLE, [(-34, -31.6, 0, 2.5), (-22, -18, 0, 2.5)]) if s < 0 else m.muro(-37.4, 16.4, -10, 16.7, 4, 6.6, PIASTRELLE, [(-34, -31.6, 0, 2.5), (-22, -18, 0, 2.5)])
        # scale fisse in testa alle banchine e discese ai binari
        z0, z1 = sorted((s * 10.4, s * 12.8)); x0, x1 = (26, 34) if s > 0 else (-34, -26); m.scala(x0, z0, x1, z1, 0, 4, 'E' if s > 0 else 'O', PIETRA, PIETRA)
        a, b = sorted((s * 34, s * 37.4)); m.b(a, *sorted((s * 10.4, s * 13))[:1], b, sorted((s * 10.4, s * 13))[1], 3.6, 4, LASTRICATO)
        for x in (-36.6, 34.6): z0, z1 = sorted((s * 3, s * 4.5)); m.scala(x, z0, x + 2, z1, F, 0, 'S' if s > 0 else 'N', CEMENTO)
        z = s * 11.9; m.pp('panchina', 'N' if s > 0 else 'S', (-24, s * 12.5), (-17, s * 12.5), (17, s * 12.5)); m.pp('bidone', 0, (-20.4, s * 12.4), (5, s * 12.4)); m.p('banco_mercato', s * -3, s * 12, 'N' if s > 0 else 'S')
    # convoglio fermo, fatto a pezzi: due vagoni attraversabili su un binario
    m.p('vagone', -20, 2.2, 90, F); m.p('vagone', 16, -2.2, 90, F)
    m.pp('server', 'S', (-35, -24.8), (-34, -24.8), (-33, -24.8)); m.pp('quadro_elettrico', 'N', (33, 25.4), (34, 25.4), y=.8); m.pp('armadietto', 'E', (-36.9, 20), (-36.9, 21.3), (-36.9, 22.6)); m.pp('scaffale', 'O', (36.9, -19), (36.9, -21)); m.pp('cassa', 0, (-26, -22), (26, 22), (32, -16), (-32, 16)); m.pp('barile', 0, (-24.6, -23), (24.8, 23)); m.pp('lavello', 'S', (24, -24.9), (26, -24.9)); m.pp('cassa_militare', 'S', (-10, -15), (10, 15)); m.pp('tubo', 'N', (-28, 25.4), (28, 25.4)); m.pp('lampada_muro', 'S', (-30, -13), (0, -13), (30, -13), y=2.9)
    # ali nord e sud: locali tecnici in fila con un corridoio di servizio; atri chiusi a ovest (chi attacca) e a est (chi difende)
    for a, b in ((-45, -26), (26, 45)): m.pavimento((-38, a, 38, b), PIASTRELLE, [(-14, a, 6, b, CEMENTO), (6, a, 24, b, CEMENTO_SPORCO)]); m.b(-38.3, a - .3 * (a < 0), 38.3, b + .3 * (b > 26), 3.4, 3.8, CONTROSOFFITTO)
    xs = (-38, -26, -14, 6, 24, 38)
    m.locali(xs, (-45, -36.5, -32.6, -26), ('ABCSE', 'ooooE', 'FGHSI'), 0, 3.4, ['AB', 'Ao', 'Bo .7', '=Co .3', 'CS .5', '=So .2', 'So .9 S', 'Eo', 'Fo .4', 'Go', 'Ho .8', 'EI .3', 'SI .6', 'GH', 'ES .4'], mat=BIANCO, morbidi='BC CS FG GH SE EI', fuori=PIASTRELLE, telaio=ACCIAIO, libero='S')
    m.locali(xs, (26, 32.6, 36.5, 45), ('FGHSI', 'ooooE', 'ABCSE'), 0, 3.4, ['AB', 'Ao', 'Bo .3', '=Co .7', 'CS .5', '=So .2', 'So .9 N', 'Eo', 'Fo .6', 'Go', 'Ho .2', 'EI .3', 'SI .4', 'FG', 'ES .6'], mat=BIANCO, morbidi='BC CS FG GH SE EI', fuori=PIASTRELLE, telaio=ACCIAIO, libero='N')
    m.spezza(-36.35, -32.75, 3.4, BIANCO, -28.7, -3.2); m.spezza(32.75, 36.35, 3.4, BIANCO, -28.7, 3)
    m.sito(-13.4, -44.2, -1, -37.2); m.sito(-13.4, 37.2, -1, 44.2)
    for s in (-1, 1):
        a, b = sorted((s * 38, s * 53)); m.pavimento((a, -22, b, 22), LASTRICATO); m.b(a, -22.3, b + .3 if s > 0 else b, 22.3, 3.4, 3.8, CONTROSOFFITTO) if s > 0 else m.b(a - .3, -22.3, b, 22.3, 3.4, 3.8, CONTROSOFFITTO)
        x = sorted((s * 38, s * 44, s * 53))
        m.locali(x, (-22, -14, -5, 5, 14, 22), ('ab', 'cb', 'cd', 'ed', 'ef') if s > 0 else ('ba', 'bc', 'dc', 'de', 'fe'), 0, 3.4, ['ab .3', 'cb .5', '=cd .5', 'ed .4', 'ef .5', 'ac', 'ce', 'bd', 'df'], mat=PIASTRELLE, fuori=PIASTRELLE, telaio=ACCIAIO, libero='O' if s > 0 else 'E')
        m.p('panchina', s * 52.4, -9, 'O' if s > 0 else 'E'); m.p('panchina', s * 52.4, 9, 'O' if s > 0 else 'E'); m.b(*sorted((s * 45.6, s * 46.4))[:1], -1.6, sorted((s * 45.6, s * 46.4))[1], 1.6, 0, 1.2, MARMO); m.p('vaso_pianta', s * 52, -20); m.p('scaffale', s * 48, 21.4, 'N'); m.p('cassa', s * 40, 20)
        # arredi delle ali
        z = s * 40; m.pp('server', 'S' if s < 0 else 'N', (-24, s * 44.4), (-23, s * 44.4), (-20, s * 44.4), (-19, s * 44.4)); m.p('scrivania', -32, s * 42, 'S' if s < 0 else 'N'); m.p('armadietto', -37.5, s * 40, 'E'); m.b(-12.4, min(z, z + s), -8, max(z, z + s), 0, 1.3, ACCIAIO); m.b(0, min(z - s, z + s * 2), 1, max(z - s, z + s * 2), 0, 2.2, LAMIERA)
        m.cassa(12, s * 41.6); m.cassa(18.6, s * 39.4, 1.3); m.p('barile', 22.8, s * 44); m.p('barile', 22, s * 44.3); m.p('quadro_elettrico', 15, s * 44.9, 'S' if s < 0 else 'N', .8); m.p('scaffale', 30, s * 44.4, 'S' if s < 0 else 'N'); m.p('cassa', 35, s * 35); m.p('cassa_militare', -10, s * 28); m.p('lavello', -30, s * 27, 'S' if s < 0 else 'N'); m.p('scaffale', 14, s * 28.6, 'S' if s < 0 else 'N')
    m.partenze('T', (-42.4, -2.4, 0, 'z'), (-49.6, -20, 0, 'z'), (-49.6, 15, 0, 'z')); m.partenze('D', (48.6, -2.4, 0, 'z'), (47, -20, 0, 'z'), (47, 15, 0, 'z'))
    m.auto, m.spawn_alto = 8, 4.1
    m.oggetti(vita=[(0, 0, 4), (0, 0, F)], scudo=[(-28, -21), (28, 21)], munizioni=[(-30, 9), (30, -9), (22, -21, 4), (-22, 21, 4), (-16, 18), (16, -18), (0, 16.6, 4)])
    return m


def uffici_cqb():
    m = Mappa('uffici-cqb', 56, 'interno')
    R = (-38, -28, 38, 28)
    # sede di un'azienda: atrio a doppia altezza a ovest, open space a nord, sale riunioni a sud, due piani attorno al nucleo ascensori
    m.pavimento(R, MOQUETTE, [(-38, -28, -20, 28, MARMO), (-20, -5, 38, 5, PIASTRELLE)])
    m.b(-38, -28, 38, 28, 7.2, 7.7, CONTROSOFFITTO)
    vet = [(-35 + i * 6, -31 + i * 6, .8, 2.8) for i in range(12)]
    alte = [(-35, -23, .4, 3), (-18, -10, .8, 2.8), (-6, 6, .8, 2.8), (11, 21, .8, 2.8), (25, 35, .8, 2.8)]
    for a, b in ((-28, -27.6), (27.6, 28)): m.muro(-38, a, 38, b, 0, 3.5, BIANCO, vet, vetro=True); m.muro(-38, a, 38, b, 3.5, 7.2, BIANCO, alte, vetro=True)
    m.muro(-38, -27.6, -37.6, 27.6, 0, 7.2, BIANCO, [(-18, -14.8, 0, 2.8), (-2, 2, 0, 3), (14.8, 18, 0, 2.8)], telaio=ACCIAIO)
    m.muro(37.6, -27.6, 38, 27.6, 0, 3.5, BIANCO, [(-21, -19, 0, 2.6), (-1.6, 1.6, 0, 2.7), (15, 17, 0, 2.6)], telaio=ACCIAIO); m.muro(37.6, -27.6, 38, 27.6, 3.5, 7.2, BIANCO, [(-18, -16, 0, 2.6), (6.2, 8.2, 0, 2.6), (19, 21, 0, 2.6)], telaio=ACCIAIO)
    for z in (-60, 46): m.palazzo((-50, z, -10, z + 14), 12, MATTONI, finestre='S' if z < 0 else 'N', piani=3); m.palazzo((2, z, 50, z + 14), 9, BEIGE, finestre='S' if z < 0 else 'N', piani=2)
    m.b(-70, -62, 70, 62, -1.5, -1.02, ASFALTO)
    # solaio del primo piano con due ballatoi sull'atrio e un vuoto sopra l'open space
    m.solaio((-20, -27.6, 37.6, 27.6), 3.2, 3.5, MOQUETTE, [(-10, -22, 12, -10), (28, -5, 30.4, 3), (-19, 12, -16.6, 20)])
    m.solaio((-37.6, -5, -20, 5), 3.2, 3.5, MARMO); m.ringhiere((-37.6, -5, -20, 5), 3.5, 'NS')
    m.scala(28, -5, 30.4, 3, 0, 3.5, 'N', CEMENTO, CEMENTO_SPORCO); m.scala(-19, 12, -16.6, 20, 0, 3.5, 'S', CEMENTO, CEMENTO_SPORCO)
    m.ringhiere((-10.1, -22.1, 12.1, -9.9), 3.5, 'NSOE', ACCIAIO, passo=4)
    for a, b in ((-27.6, -5), (5, 27.6)): m.ringhiera(-19.95, a, -19.95, b, 3.5)
    # nucleo: ascensori, bagni, vani tecnici (pieno al centro, attraversabile sui lati)
    m.stanza((-8, -4, 10, 4), 0, 3.2, MARMO, {'N': [(-6, -4.2, 0, 2.5)], 'S': [(6.2, 8, 0, 2.5)], 'O': [], 'E': []}, t=.3); m.muro(-2.2, -3.7, -2, 3.7, 0, 3.2, CARTONGESSO, [(.6, 2.4, 0, 2.5)]); m.muro(3.6, -3.7, 3.8, 3.7, 0, 3.2, CARTONGESSO, [(-2.6, -.8, 0, 2.5)])
    m.stanza((-8, -4, 10, 4), 3.5, 7.2, MARMO, {'N': [(6, 7.8, 0, 2.5)], 'S': [(-6, -4.2, 0, 2.5)]}, t=.3); m.muro(.6, -3.7, .8, 3.7, 3.5, 7.2, CARTONGESSO, [(-.9, .9, 0, 2.5)])
    for x in (-1, 2.2):
        for z0, z1 in ((-4.06, -4), (4, 4.06)): m.d(x - .7, z0, x + .7, z1, 0, 2.4, ACCIAIO)
    m.pp('lavello', 'E', (-7.7, 1), (-7.7, 2.6)); m.pp('armadietto', 'O', (9.7, -2), (9.7, .4)); m.p('quadro_elettrico', 1, 3.7, 'N', .8)
    # piano terra: corridoio centrale, open space a nord, tre sale a sud, archivio e server a est
    m.parete(-20.1, -27.6, -19.9, -5, 3.2, varchi=[(-15, -12.6)], vetrate=[(-25, -19, .1, 2.6)]); m.parete(-20.1, 5, -19.9, 27.6, 3.2, porte=[(9, 1)], vetrate=[(13, 19, .1, 2.6)], varchi=[(22.6, 24.6)])
    m.parete(-19.9, -6.6, 24, -6.4, 3.2, varchi=[(-17, -14.6), (-1, 2), (17, 19.4)], vetrate=[(-12, -5, .9, 2.4), (6, 13, .9, 2.4)])
    m.parete(-19.9, 6.4, 37.6, 6.6, 3.2, varchi=[(-14.4, -12), (31, 33.4)], porte=[(4, 1), (18, 1)], vetrate=[(-6, 0, .1, 2.6), (8, 14, .1, 2.6)])
    m.parete(-8.1, 6.6, -7.9, 27.6, 3.2, porte=[(23, 1)]); m.parete(5.9, 6.6, 6.1, 27.6, 3.2, porte=[(14, -1)]); m.parete(23, 6.6, 23.2, 27.6, 3.2, porte=[(21, 1)])
    m.parete(23.9, -27.6, 24.1, -6.6, 3.2, porte=[(-22, 1), (-10, 1)]); m.parete(24.1, -16.1, 37.6, -15.9, 3.2, varchi=[(33, 35)])
    m.b(-4, 14.6, 3, 17, 0, .75, LEGNO_SCURO); m.b(11, 15.4, 18, 17.8, 0, .75, LEGNO_SCURO); m.b(-37, -2, -33, 2, 0, 1.1, LEGNO_SCURO)
    
    for x in (-15, -6.5, 2, 10.5, 18.5):
        for z in (-24.4, -14): m.b(x - 1.7, z - .05, x + 1.7, z + .05, 0, 1.4, AZZURRO); m.p('scrivania', x, z + .55, 'S'); m.p('scrivania', x, z - .55, 'N')
    m.pp('server', 'S', (27, -26), (28, -26), (29, -26), (32, -26), (33, -26)); m.pp('scaffale', 'S', (27, -12), (30, -12)); m.pp('scaffale', 'N', (27, -8.4), (36, -15.2)); m.pp('scaffale', 'O', (36.9, 14), (36.9, 17))
    m.pp('divano', 'E', (-36.4, -16), (-36.4, 14)); m.pp('divano', 'S', (-30, -24)); m.pp('divano', 'N', (-30, 24)); m.pp('vaso_pianta', 0, (-36.6, -26), (-36.6, 26), (-21.4, -26), (-21.4, 26), (24.6, 4.4), (36.6, -4.2)); m.b(-31, -13, -27, -9, 0, 1, MARMO); m.b(-31, 9, -27, 13, 0, 1, MARMO); m.pilastri((-28,), (-4.6, 4.6), 0, 3.2, MARMO, .6)
    # primo piano: uffici singoli a sud, direzione a est, ballatoio attorno al vuoto
    m.parete(-19.9, 8.4, 37.6, 8.6, 3.7, porte=[(-11, 1), (3, 1), (15, 1), (31, 1)], vetrate=[(-6, 0, .1, 2.6), (7, 12, .1, 2.6), (19, 27, .9, 2.4)], y=3.5)
    m.parete(-8.1, 8.6, -7.9, 27.6, 3.7, varchi=[(18, 20)], y=3.5); m.parete(9, 8.6, 9.2, 27.6, 3.7, varchi=[(22, 24)], y=3.5); m.parete(23, 8.6, 23.2, 27.6, 3.7, porte=[(12, 1)], y=3.5)
    m.parete(18.9, -27.6, 19.1, -5, 3.7, porte=[(-20, 1), (-8, 1)], vetrate=[(-16, -11, .9, 2.4)], y=3.5); m.parete(19.1, -14.1, 37.6, -13.9, 3.7, varchi=[(24, 26)], y=3.5)
    m.pp('scrivania', 'N', (-14, 25), (0, 25), (15, 24), (30, 22), (30, -24), (24, -9), y=3.5); m.pp('scaffale', 'N', (-12, 27.2), (4, 27.2), (19, 27.2), (34, 27.2), y=3.5); m.p('divano', 34, -20, 'O', 3.5)
    # ala est su due piani: archivi, sala controllo, mensa; portineria chiusa a ovest
    zs = (-28, -15, -5, 5, 16, 28)
    m.pavimento((38, -28, 54, 28), MOQUETTE, [(46, -28, 54, -15, PIASTRELLE)]); m.pavimento((-54, -18, -38, 18), MARMO)
    m.locali((38, 41.6, 54), zs, ('cA', 'cB', 'cc', 'cD', 'cE'), 0, 3.2, ['cA .7', 'cB .4', 'cD .6', 'cE .3', 'AB .8', 'DE .7'], fuori=BIANCO, libero='O')
    m.spezza(38, 41.45, 3.2, BIANCO, -16.8, 6.3, asse='z')
    for a, b, mat in ((3.2, 3.35, CONTROSOFFITTO), (3.35, 3.5, MOQUETTE)): m.solaio((38, -28.15, 54.15, 28.15), a, b, mat, [(50.8, -3.4, 53.2, 4.2)])
    m.scala(50.8, -3.4, 53.2, 4.2, 0, 3.5, 'S', CEMENTO)
    m.locali((38, 41.6, 54), zs, ('dF', 'dF', 'dG', 'dG', 'dH'), 3.5, 3.4, ['dF .3', '=dG .2', 'dH .6', 'GH .3', 'FG .3'], fuori=BIANCO, libero='O'); m.b(38, -28.15, 54.15, 28.15, 6.9, 7.3, CONTROSOFFITTO)
    m.locali((-54, -46, -38), (-18, -8, 8, 18), ('ab', 'ii', 'ef'), 0, 3.4, ['ab', 'ef', '=ib', '=if', 'ai', 'ei'], fuori=BIANCO, telaio=ACCIAIO, libero='E'); m.b(-54.15, -18.15, -38, 18.15, 3.4, 3.7, CONTROSOFFITTO)
    m.b(-48, -3, -47, 3, 0, 1.1, MARMO); m.pp('divano', 'S', (-50, -17), (-42, -17)); m.pp('divano', 'N', (-42, 17))
    m.pp('scaffale', 'O', (53.4, -26), (53.4, -23), (53.4, -10)); m.b(45, 9, 50, 10.4, 0, .85, LEGNO_SCURO); m.b(45, 20, 49, 21.4, 0, 1, MARMO)
    m.pp('server', 'S', (46, -27), (47, -27), (50, -27), (51, -27), y=3.5); m.b(44.6, -20, 50, -18.6, 3.5, 4.5, ACCIAIO); m.pp('scrivania', 'N', (46, -8), (47, 13), (47, 25), y=3.5)
    m.sito(26, -15, 36.6, -7.6); m.sito(24, 10, 34, 20, 3.5)
    m.partenze('T', (-53, -2.4, 0, 'z'), (-52, -15.6, 0, 'z'), (-52, 10.8, 0, 'z')); m.partenze('D', (43.4, -2.4, 0, 'z'), (45, -15, 3.5, 'z'), (50.4, 18, 0, 'z'))
    m.auto, m.spawn_alto = 10, 3.6
    m.oggetti(vita=[(-28, 0, 3.5), (0, 11)], scudo=[(28, -20, 3.5), (30, 12)], munizioni=[(-28, -18), (-28, 18), (2, -19), (20, 0), (-13, 14, 3.5), (18, 14, 3.5), (0, -25, 3.5), (30, -20)])
    return m


def deposito_cqb():
    m = Mappa('deposito-cqb', 56, 'interno')
    R = (-40, -30, 40, 30)
    # rimessa di mezzi: baie con fosse a nord, corsia centrale, gabbie e ricambi a sud, uffici in quota a est
    fosse = [(-31, -22, -29, -12), (-15, -22, -13, -12), (1, -22, 3, -12)]
    m.pavimento(R, CEMENTO, [(*f, None) for f in fosse] + [(-39.5, -4, 39.5, 4, ASFALTO)], spessore=2.4)
    for f in fosse:
        m.b(*f, -2.4, -1.3, CEMENTO_SPORCO); m.scala(f[0], -22, f[2], -20, -1.3, 0, 'N', ACCIAIO); m.scala(f[0], -14, f[2], -12, -1.3, 0, 'S', ACCIAIO); m.d(f[0] - .3, -22, f[0], -12, 0, .02, GIALLO); m.d(f[2], -22, f[2] + .3, -12, 0, .02, GIALLO)
    m.stanza(R, 0, 8, MATTONI, {'O': [(-19, -17, 0, 2.6), (-3.4, 3.4, 0, 3.2), (18, 20, 0, 2.6)], 'N': [(-33, -31, 0, 2.6), (-13, -11, 0, 2.6), (2, 4, 0, 2.6), (25, 27, 0, 2.6)], 'S': [(-30, -22, 5, 7), (-10, -2, 5, 7)]}, t=.5, vetro=True)
    m.b(*R, 8, 8.5, LAMIERA)
    for x in (-24, -8, 8, 24): m.d(x - .2, -29.5, x + .2, 29.5, 7.2, 8, ACCIAIO)
    m.pilastri((-24, -8, 8, 24), (-7, 7), 0, 7.2, CEMENTO, .7, GIALLO)
    # setti delle baie
    for x in (-22.2, -6.2, 9.8): m.muro(x - .2, -29.5, x + .2, -9, 0, 4, CEMENTO, [(-26.6, -24, 0, 2.7)])
    m.b(-39.5, -10, -34.5, -9.6, 0, 2.4, CEMENTO); m.b(-26.6, -10, -22.4, -9.6, 0, 1.2, CEMENTO); m.b(-10, -10, -6.4, -9.6, 0, 2.4, CEMENTO); m.b(5.6, -10, 9.6, -9.6, 0, 1.2, CEMENTO)
    m.p('furgone', -34.8, -17, 'S'); m.p('furgone', -10, -16, 'N'); m.p('auto', 6.6, -17, 'S'); m.pp('auto', 'E', (-26, 1.8)); m.p('furgone', 3, -1.8, 90); m.p('auto', 28, 1.6, 95)
    m.pp('scaffale', 'S', (-36, -29), (-26, -29), (-18, -29), (-2, -29), (6, -29)); m.pp('scaffale', 'O', (-22.9, -20), (-6.9, -20), (9.1, -18)); m.pp('barile', 0, (-38.6, -11), (-20, -11), (-19.2, -11.5), (-4, -11), (-4.6, -26)); m.pp('cassa_militare', 'S', (-37, -8), (-3, -8), (13, 8))
    # palazzina uffici a est su due livelli
    m.stanza((14, -29.5, 39.5, -9), 0, 3.2, BEIGE, {'S': [(18, 20.4, 0, 2.6), (24, 30, .9, 2.5), (34, 36.4, 0, 2.6)], 'O': [(-20, -17.6, 0, 2.6)]}, t=.3, telaio=ACCIAIO)
    m.parete(14.3, -19.4, 39.5, -19.2, 3.2, porte=[(17, 1), (36, 1)], varchi=[(26, 28)]); m.parete(23, -29.5, 23.2, -19.4, 3.2, porte=[(-23, 1)]); m.parete(31, -19.2, 31.2, -9.3, 3.2, varchi=[(-15, -13)])
    m.solaio((14, -29.5, 39.5, -7), 3.2, 3.5, PIASTRELLE, [(24.4, -28.8, 31.6, -26.6)]); m.scala(24.4, -28.8, 31.6, -26.6, 0, 3.5, 'E', CEMENTO)
    m.stanza((14, -29.5, 39.5, -9), 3.5, 6.6, BEIGE, {'S': [(16, 21, .9, 2.4), (24, 26.4, 0, 2.6), (30, 37, .9, 2.4)], 'O': [(-22, -16, .9, 2.4), (-13, -10.6, 0, 2.6)]}, t=.3, telaio=ACCIAIO); m.b(13.8, -29.5, 39.5, -8.8, 6.6, 6.8, CONTROSOFFITTO); m.parete(14.3, -17.1, 39.5, -16.9, 3.1, varchi=[(20, 22), (34, 36)], y=3.5)
    m.b(11.4, -14, 14, -7, 3.3, 3.5, GRIGLIATO); m.ringhiera(11.45, -14, 11.45, -7, 3.5); m.ringhiera(14, -7.05, 21, -7.05, 3.5); m.ringhiera(24, -7.05, 39.5, -7.05, 3.5)
    # passerella che scavalca la corsia fino al soppalco dei ricambi
    m.passerella(21.2, -7, 23.8, 9, 3.5, GRIGLIATO, 'OE', ACCIAIO)
    m.solaio((6, 9, 39.5, 29.5), 3.2, 3.5, GRIGLIATO, [(8, 26.4, 16, 29)]); m.scala(8, 26.4, 16, 29, 0, 3.5, 'E', GRIGLIATO); m.pilastri((12, 32), (15, 24), 0, 3.2, ACCIAIO, .35); m.ringhiera(6, 9.05, 21.1, 9.05, 3.5); m.ringhiera(23.9, 9.05, 39.5, 9.05, 3.5); m.ringhiera(6.05, 9.1, 6.05, 24, 3.5)
    m.b(5.4, 24.2, 6, 29.5, 3.3, 3.5, GRIGLIATO); m.scala(3, 16, 5.4, 24.2, 0, 3.5, 'S', GRIGLIATO); m.b(3, 24.2, 5.4, 29.5, 3.3, 3.5, GRIGLIATO)
    for x, z in ((14, 14), (14, 20), (27, 13), (27, 19), (35, 16)): m.p('scaffale', x, z, 'S', 3.5); m.p('scaffale', x + 1.6, z, 'S', 3.5); m.p('scaffale', x + .8, z - .6, 'N', 3.5)
    # gabbie di rete sotto e a ovest: corridoio a gomito fra i box
    def gabbia(x0, z0, x1, z1, ap): m.stanza((x0, z0, x1, z1), 0, 2.6, GRIGLIATO, ap, t=.12)
    for i in range(3):
        x = -37 + i * 11
        gabbia(x, 10, x + 8.6, 17.4, {'N': [(x + 1, x + 3, 0, 2.4)], 'S': [(x + 5.6, x + 7.6, 0, 2.4)]}); gabbia(x, 20.6, x + 8.6, 29.5, {'N': [(x + 5, x + 7, 0, 2.4)], 'E': [(24, 26, 0, 2.4)]})
        m.pp('scaffale', 'E', (x + .5, 14.6), (x + .5, 24), (x + .5, 26)); m.p('cassa', x + 6.6, 12.4 + i, i * 7); m.p('cassa', x + 3.4, 28, i * 11); m.p('bancale', x + 4, 15.4)
    for x, z, a, b in ((9, 11, 12.6, 13), (18, 12, 21.6, 14), (27, 11, 30, 15), (17, 20, 23, 21.4), (28, 21, 31, 27), (35, 12, 37, 18)): m.b(x, z, a, b, 0, 2, CASSA)
    m.pp('barile_ruggine', 0, (37, 25), (38, 24.4), (37.9, 25.6), (19, 27)); m.pp('new_jersey', 'E', (-14, 0), (16, -2)); m.pp('lampada_muro', 'N', (-32, 29.5), (-16, 29.5), (0, 29.5), y=4.4); m.pp('lampada_muro', 'S', (-38, -29.5), (-20, -29.5), (8, -29.5), y=4.2); m.pp('scrivania', 'N', (18, -26), (30, -11), (36, -25)); m.pp('armadietto', 'O', (39.2, -13), (39.2, -14.2)); m.pp('scrivania', 'S', (18, -26), (30, -13), (36, -21), y=3.5); m.pp('server', 'S', (22, -28.8), (21, -28.8), y=3.5)
    # officine e magazzini chiusi a nord, corpo di guardia a ovest
    m.pavimento((-40, -52, 40, -30), CEMENTO, [(-40, -52, -20, -40, PIASTRELLE), (14, -52, 40, -40, PIASTRELLE)]); m.pavimento((-55, -24, -40, 24), CEMENTO_SPORCO)
    m.locali((-40, -29, -18, -4, 8, 20, 40), (-52, -40, -36, -30), ('ABCDEF', 'ooooog', 'GGHHIg'), 0, 3.6,
             ['Ao', 'AB .3', 'Bo .6', '=Co .3', 'CD .3', 'Do .7', 'DE .7', 'Eo', 'EF .3', 'Fg .8', 'og', 'Go .2', '=Go .9', 'Ho .5', 'GH', 'Io .6', 'Ig', 'HI'], mat=CEMENTO, morbidi='AB BC CD DE EF GH HI', fuori=MATTONI, telaio=ACCIAIO, libero='S')
    m.spezza(-39.85, -36.15, 3.6, CEMENTO, -30.6, -1.2)
    m.b(-40.15, -52.15, 40.15, -30, 3.6, 4, CONTROSOFFITTO)
    m.locali((-55, -47, -40), (-24, -8, 8, 24), ('ab', 'cd', 'ef'), 0, 3.6, ['ab .3', '=cd', 'ef .7', 'ac', 'bd .3', 'ce', 'df .6'], mat=CEMENTO, morbidi='ab cd ef', fuori=MATTONI, telaio=ACCIAIO, libero='E'); m.b(-55.15, -24.15, -40, 24.15, 3.6, 4, CONTROSOFFITTO)
    m.pp('scrivania', 'S', (-37, -50.6), (-24, -50.6), (1, -50.6)); m.pp('scaffale', 'S', (-14, -51.4), (-11, -51.4), (12, -51.4), (26, -51.4), (30, -51.4)); m.pp('armadietto', 'O', (39.3, -48), (39.3, -46.8), (39.3, -45.6)); m.p('lavello', 34, -51.2, 'S'); m.p('panchina', 27, -44, 'S')
    m.cassa(-9, -45); m.cassa(-7.6, -45.4, 1.2); m.cassa(4, -45, 1.3); m.b(-25, -46.4, -21, -45, 0, 1, ACCIAIO); m.pp('barile', 0, (-39, -41), (-19, -51), (18.6, -41.4)); m.pp('cassa', 0, (-36, -32), (-10, -31.4), (16, -34), (34, -33)); m.pp('bidone', 0, (-22, -31), (38, -31))
    m.pp('scaffale', 'E', (-54.4, -20), (-54.4, 20)); m.p('scrivania', -43.4, -12, 'S'); m.p('cassa_militare', -52, -10); m.p('cassa_militare', -43, 21); m.p('cassa', -53.6, 10)
    m.sito(-4.6, -28, 8.6, -23); m.sito(24, 21.6, 38, 28.6)
    m.partenze('T', (-53, -2.4, 0, 'z'), (-52, -19, 0, 'z'), (-52, 13, 0, 'z')); m.partenze('D', (30, -47), (24, -22, 3.5), (10, -47))
    m.auto, m.spawn_alto = 10, 3.6
    m.oggetti(vita=[(-14, -17, -1.3), (26, 25)], scudo=[(22.5, 0, 3.5), (-22, 19)], munizioni=[(-38, 0), (36, 0), (20, -23), (20, 17, 3.5), (30, -20, 3.5), (-9.5, 26), (-29, -26), (0, 8)])
    return m


MAPPE = {f.__name__.replace('_', '-'): f for f in (distretto_competitiva, terminale_competitiva, stazione_cqb, uffici_cqb, deposito_cqb)}
