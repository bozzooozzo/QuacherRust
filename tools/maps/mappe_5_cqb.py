"""Mappe CQB a squadre: molti locali chiusi, due siti per la bomba, partenze separate."""
from kit import *


def casa_cqb():
    m = Mappa('casa-cqb', 46, 'tramonto')
    # villa di campagna: due piani di stanze, garage, dependance e serra; giardino murato attorno
    m.pavimento((-44, -34, 44, 34), ERBA, [(-24, -16, 15, 16, ASSI), (-24, -16, -8, -8, PIASTRELLE), (8, -16, 15, -8, PIASTRELLE), (15, -16, 24, 16, CEMENTO), (1.8, 16, 6.2, 34, LASTRICATO), (24, -7, 44, 1, LASTRICATO), (-24, -21, 8, -16, LASTRICATO)])
    m.confine((43, 33))
    m.stanza((-44, -34, 44, 34), 0, 2.7, MATTONI, t=.5); m.stanza((-44.2, -34.2, 44.2, 34.2), 2.7, 2.9, CEMENTO, t=.9)
    for x0, x1, h, mat in ((-54, -24, 7, BEIGE), (-16, 12, 6, BIANCO), (18, 50, 8, MATTONI)):
        m.palazzo((x0, -50, x1, -41), h, mat, finestre='S', piani=2); m.palazzo((-x1, 41, -x0, 50), h + .6, mat, finestre='N', piani=2)
    m.b(-60, -56, 60, 56, -1.5, -1.02, ASFALTO)
    xs, zs = (-24, -16, -8, 0, 8, 15, 24), (-16, -8, -4.2, 4.4, 16)
    H = (-24.15, -16.15, 24.15, 16.15)
    m.locali(xs, zs, ('CCSSBG', 'HHHHHG', 'PPJITG', 'DDKITL'), 0, 3.2,
             ['CH .15', 'CS', 'SH .7', 'BH', 'HG', '=PH .3', '=PD', 'JP', 'JI .85', 'JK .3', 'KD .8', 'KI .6', '=IH .97', 'HT', 'TI .2', 'TL .3', 'GL',
              'C. N .3', 'P. O', '=I. S', '=G. E .4', 'L. S', '~C. O', '~S. N .2', '~S. N .8', '~D. O', '~D. S .25', '~D. S .8', '~T. S', '~K. S', '~G. N .3'], duri='CH BH HG PH IH', fuori=BEIGE, telaio=BIANCO, cornici=False)
    m.solaio(H, 3.2, 3.35, CONTROSOFFITTO, [(5.2, -3.4, 7.6, 3.8), (21.4, -14, 23.6, -6.8)]); m.solaio(H, 3.35, 3.5, ASSI, [(5.2, -3.4, 7.6, 3.8), (21.4, -14, 23.6, -6.8)])
    m.scala(5.2, -3.4, 7.6, 3.8, 0, 3.5, 'S', ASSI); m.scala(21.4, -14, 23.6, -6.8, 0, 3.5, 'S', GRIGLIATO)
    m.locali(xs, zs, ('AAAQQM', 'HHHHHM', 'NNUVOM', 'KKWVOX'), 3.5, 3,
             ['AH .1', 'AH .85', 'AQ', 'QH .8', 'HM', 'NH .5', 'NK .7', 'KW .6', '=VH .1', 'UH .3', 'NU .4', 'UV .8', 'UW .7', 'WV .4', 'OH', 'OX', 'MX', '~A. N .2', '~A. N .8', '~A. O', '~N. O', '~K. S', '~V. S', '~W. S', '~X. S', '~M. E .7', '~Q. N', '~M. N'], duri='AH QH NH VH', fuori=BEIGE, telaio=BIANCO, cornici=False)
    m.ringhiera(5.12, -3.3, 5.12, 3.3, 3.5, LEGNO_SCURO); m.ringhiera(21.32, -14, 21.32, -7.3, 3.5, LEGNO_SCURO)
    m.b(*H[:2], *H[2:], 6.5, 6.65, CONTROSOFFITTO); m.falde(H, 6.65, 4.2)
    m.sito(-21, -15, -9, -9, 3.5); m.sito(15.6, -5, 23.4, 3.4)
    m.spezza(-7.85, -4.35, 3.2, CARTONGESSO, -12.5, -4.6); m.spezza(-7.85, -4.35, 3, CARTONGESSO, -13, 1.6, y=3.5)
    # piano terra
    m.b(-19, -13, -13.5, -11.6, 0, .95, MARMO); m.pp('lavello', 'S', (-22, -15.4), (-20.6, -15.4), (-13, -15.4)); m.p('armadietto', -10, -15.5, 'S'); m.p('divano', -3, -10, 'N'); m.p('divano', 2.6, -13.6, 'O'); m.p('scaffale', 5.6, -8.5, 'N'); m.p('vaso_pianta', 7.2, -15.2)
    m.p('lavello', 11, -15.4, 'S'); m.p('lavello', 13.4, -15.4, 'S'); m.b(-20, -1.4, -15, .6, 0, .85, LEGNO_SCURO); m.pp('sedia', 'S', (-19, -2.2), (-16, -2.2)); m.pp('sedia', 'N', (-19, 1.4), (-16, 1.4)); m.p('scaffale', -8.6, 1, 'O')
    m.p('divano', -18, 9.4, 'S'); m.p('divano', -21.6, 12, 'E'); m.p('scaffale', -12.6, 4.9, 'S'); m.b(-13.4, 10, -11.6, 13, 0, 1.25, LEGNO_SCURO)
    m.p('vaso_pianta', 1, 15); m.p('divano', -5, 2.4, 'N'); m.p('scaffale', -7.4, 11, 'E'); m.p('scrivania', -3.4, 7.4, 'S'); m.p('armadietto', 7.4, 7.4, 'O'); m.p('scrivania', 11.4, 1, 'S'); m.p('sedia', 11.4, 2.4, 'N'); m.p('scaffale', 14.5, 10, 'O'); m.p('scaffale', 9.6, 15.5, 'N')
    m.p('auto', 18.4, -1, 'S'); m.p('cassa', 16.2, -9.6); m.p('scaffale', 17, -15.5, 'S'); m.p('barile', 22.8, 3.6); m.p('lavello', 23.5, 8, 'O'); m.p('lavello', 23.5, 9.6, 'O'); m.p('cassa', 17.4, 12)
    # primo piano
    m.p('letto', -20.8, -11.4, 'E', 3.5); m.p('armadietto', -15, -15.5, 'S', 3.5); m.cassa(-10.6, -13.8, 1.2, 3.5, LEGNO_SCURO); m.p('divano', -4, -9, 'N', 3.5); m.p('letto', 5, -14, 'S', 3.5); m.p('scrivania', 13, -13, 'O', 3.5); m.p('scaffale', 9.6, -8.5, 'N', 3.5)
    m.p('letto', -21, 1.6, 'E', 3.5); m.p('scaffale', -12, 3.9, 'N', 3.5); m.p('letto', -20, 13, 'N', 3.5); m.p('scrivania', -10.4, 13, 'O', 3.5); m.p('divano', -4, 14.6, 'N', 3.5); m.p('scaffale', -7.4, 9, 'E', 3.5); m.p('letto', -5.6, 1.4, 'N', 3.5); m.p('armadietto', -1, 1.6, 'O', 3.5); m.p('scrivania', -2, 9, 'O', 3.5)
    m.p('lavello', 14.4, 6, 'O', 3.5); m.b(9, 12.6, 13, 14.6, 3.5, 4.1, MARMO); m.p('scaffale', 17, 3.9, 'N', 3.5); m.pp('cassa', 0, (17.4, -3), (20, 8), y=3.5); m.p('scaffale', 23.4, 12, 'O', 3.5)
    # portico, dependance (ovest), serra e capanno (est), siepi alte
    m.tettoia(-24, -20.8, 8, -16.2, 3, TEGOLE, LEGNO_SCURO, passo=8, lati='N'); m.pp('panchina', 'S', (-18, -18), (2, -18))
    m.locali((-41, -34, -29), (-22, -13, -4), ('ab', 'cb'), 0, 3, ['ab', 'cb .2', 'ac', 'c. S', 'b. E .7', '~a. N', '~a. O'], fuori=BIANCO); m.b(-41.4, -22.4, -28.6, -3.6, 3, 3.25, CEMENTO)
    m.p('letto', -39.4, -19, 'S'); m.p('lavello', -40.3, -8, 'E'); m.p('divano', -30, -18, 'O'); m.p('scaffale', -36, -12.5, 'S')
    m.locali((30, 36, 41), (8, 18, 26), ('ef', 'eg'), 0, 2.8, ['ef .7', '=eg', 'e. O .2', 'f. N', 'g. S', '~e. S'], fuori=ASSI, t=.24); m.b(29.6, 7.6, 41.4, 26.4, 2.8, 3, LAMIERA)
    m.p('scaffale', 38.4, 17.4, 'N'); m.p('banco_mercato', 33, 15, 'E'); m.p('cassa', 39.6, 24); m.p('barile', 31, 24.6)
    m.stanza((28, -28, 40, -18), 0, 2.8, VETRO, {'O': [(-24, -22, 0, 2.4)], 'S': [(33, 35, 0, 2.4)]}, t=.12); m.pp('banco_mercato', 'S', (31.6, -25), (36, -25), (31.6, -20.6)); m.b(27.9, -28.1, 40.1, -17.9, 2.8, 2.9, VETRO)
    for r in ((-40, 6, -28, 7), (-28, 6, -27, 14), (-14, 22, -8, 23), (8, 22, 18, 23), (26, -14, 27, -9), (-18, -28, -6, -27), (4, -27, 14, -26)): m.b(*r, 0, 1.9, ERBA)
    m.pp('albero', 0, (-36, 14), (-20, 26), (22, 28), (18, -26), (-12, -30)); m.pp('cespuglio', 0, (-32, 28), (12, 30), (-26, -30), (40, 2)); m.p('auto', 36, -3.2, 'E'); m.p('cassonetto', 25.6, 12, 'O'); m.p('cassa', -26, 18, 10); m.p('cassa', 26, 4, 10)
    m.partenze('T', (-41, 23), (-41, -31), (34, -32), (31, 28.4)); m.partenze('D', (-7, -14.6), (-18, 6.4, 3.5), (9.2, 4.6))
    m.auto, m.spawn_alto = 8, .3
    m.oggetti(vita=[(-12, -10)], scudo=[(3, 10, 3.5)], munizioni=[(-3, 9), (-22, -6), (12, -10), (18, 14, 3.5), (-12, -6, 3.5), (-32, -8), (33, 21), (-2, 28)])
    return m


def magazzino_cqb():
    m = Mappa('magazzino-cqb', 48, 'interno')
    # polo logistico: salone di scaffali al centro, uffici e laboratori a nord con un secondo piano, celle e officina a sud
    R = (-46.5, -34.5, 46.5, 34.5)
    m.guscio(R, 8, LAMIERA, (CEMENTO, (-46, -34, 34, -12.4, PIASTRELLE), (-14, 16, 10, 34, CEMENTO_SPORCO), (34, -12.4, 46, 12.4, CEMENTO_SPORCO)), LAMIERA, {'E': [(-6, 0, 0, 4)], 'O': [(1, 6, 0, 4)]})
    m.b(46.5, -6, 46.7, 0, 0, 4, ACCIAIO); m.b(-46.7, 1, -46.5, 6, 0, 4, ACCIAIO)
    for x in (-30, -14, 2, 18): m.b(x - .2, -12.2, x + .2, 34, 7.2, 7.8, ACCIAIO)
    xs, zs = (-46, -36, -26, -14, -2, 10, 22, 34, 46), (-34, -25, -16, -12.4, 0, 12.4, 16, 25, 34)
    m.locali(xs, zs, ('UUVVWWXX', 'UYYVWWXK', 'ccccccck', 'LhhhhhhR', 'LhhhhhhR', 'dddddddd', 'EEFGGJJQ', 'EEFGGJJQ'), 0, 3.2,
             ['UY .5', 'UV', 'Vc .2', 'Yc .3', 'VW .6', 'Wc .1', 'Wc .9', 'WX .3', 'Xc', 'XK', 'Kk', 'ck', 'Uc', 'Lc', '=Lh .25', 'Ld', '=ch .08', 'ch .5', '=ch .93', '=dh .2', 'dh .55', '=dh .95', '=Rh .7', 'Rd', 'kR',
              'Ed .3', 'EF .7', 'Fd', 'FG .3', '=Gd .15', 'Gd .95', 'GJ .75', 'Jd .5', 'JQ .3', 'Qd', '#Yc .85', '#Vc .85', '~Lh .85'], mat=BIANCO, morbidi='UV VW WX Wc EF FG GJ JQ Fd')
    for a, b, mat in ((3.2, 3.35, CONTROSOFFITTO), (3.35, 3.5, PIASTRELLE)): m.solaio((-46, -34, 46, 34), a, b, mat, [(-46, -12.25, 46, 12.25), (-34, -30, -26.4, -27.6), (24, -30, 31.6, -27.6)])
    m.b(-46, -12.25, -36.15, 12.25, 3.2, 3.5, LAMIERA); m.b(34.15, -12.25, 46, 12.25, 3.2, 3.5, LAMIERA)
    # secondo piano a nord, col ballatoio sul salone
    m.scala(-34, -30, -26.4, -27.6, 0, 3.5, 'E', CEMENTO); m.scala(24, -30, 31.6, -27.6, 0, 3.5, 'O', CEMENTO)
    m.locali(xs, zs[:3], ('11223344', '11223344'), 3.5, 3, ['12 .7', '23 .2', '34 .7', '1. S .6', '2. S .4', '3. S .3', '4. S .4', '~1. S .15', '~2. S .85', '~3. S .8', '~4. S .9'], mat=BIANCO, morbidi='12 23 34', fuori=BIANCO)
    m.b(-46.15, -34.15, 46.15, -15.85, 6.5, 6.7, CONTROSOFFITTO); m.ringhiera(-36, -12.33, 34, -12.33, 3.5)
    m.scala(-9, -12.2, -6.6, -4.4, 0, 3.5, 'N', GRIGLIATO)
    m.spezza(-15.85, -12.55, 3.2, BIANCO, -24.5, 9); m.spezza(12.55, 15.85, 3.2, BIANCO, -32, 13)
    m.sito(11, -33, 21, -26); m.sito(18.6, 22, 25.4, 32)
    # salone: scaffalature sfalsate, bancali, muletti
    def corsia(x0, x1, z, piani=(1.6, 3.2, 4.8)):
        for y in piani: m.b(x0, z - .46, x1, z + .46, y, y + .12, GIALLO)
        n = round((x1 - x0) / 3)
        for i in range(n + 1):
            x = x0 + (x1 - x0 - .12) * i / n
            for s in (-.6, .48): m.b(x, z + s, x + .12, z + s + .12, 0, 5.8, CONT_BLU)
        for i in range(n):
            x = x0 + (x1 - x0) * (i + .5) / n
            for k, y in enumerate((0,) + piani):
                if (i * 2 + k + round(z)) % 3: m.b(x - 1.1, z - .45, x + 1.1, z + .45, y + (.12 if y else 0), y + (.12 if y else 0) + 1.1 + .2 * ((i + k) % 2), CASSA)
    for x0, x1, z in ((-32, -20, -7), (-32, -20, -1), (-32, -20, 5), (-1, 11, -7), (16, 28, -4), (-14, -2, 2), (4, 16, 2), (-14, -2, 8), (19, 31, 5)): corsia(x0, x1, z)
    m.container(20.4, 8.4, 'x', CONT_ROSSO); m.pp('bancale', 'S', (-17, -4), (-17, 5), (13, -9), (30, -8)); m.pp('cassa', 0, (-17, -4), (13, -9), (30, -8), y=.15)
    # officina, celle, ricarica muletti, carico
    m.pp('scrivania', 'S', (-42, 18.4), (-30, 32)); m.pp('scaffale', 'E', (-45.4, 24), (-45.4, 27)); m.cassa(-36, 24); m.cassa(-34.7, 24.4, 1.2); m.pp('barile', 0, (-27.4, 17), (-28.2, 17.6), (-45, 33))
    m.pp('scaffale', 'E', (-25.4, 22), (-25.4, 28)); m.pp('cassa_militare', 'S', (-18, 30), (-16.6, 20)); m.cassa(-20, 25, 1.3)
    for x, z in ((-11, 19), (-11, 26), (-5, 30), (1, 20), (7, 21.4)): m.b(x - 1, z - .8, x + 1, z + .8, 0, 1.5 + (x % 2) * .4, CASSA)
    m.pp('scaffale', 'S', (13, 16.6), (17, 16.6), (25, 16.6)); m.b(17, 22, 18, 29, 0, 2.2, LAMIERA); m.b(26, 20, 27, 27, 0, 2.2, LAMIERA); m.pp('cassa', 0, (12, 30), (22, 32), (31, 24)); m.pp('armadietto', 'O', (45.4, 20), (45.4, 21.2), (45.4, 22.4)); m.p('panchina', 40, 28, 'S')
    m.p('furgone', 40, -6, 'S'); m.cassa(36, 4); m.cassa(36.2, 5.4, 1.2); m.p('bancale', 42, 8); m.pp('barile', 0, (45, 10), (45, 11)); m.pp('cassa', 0, (-44, -9), (-38, 9), (-44, 9)); m.p('new_jersey', -40.6, -2, 'S')
    # uffici a terra e laboratorio
    m.pp('scrivania', 'S', (-42, -30), (-40, -21), (-8, -30), (-20, -30)); m.pp('sedia', 'N', (-42, -28.8), (-8, -28.8), (-20, -28.8)); m.pp('armadietto', 'S', (-45, -33.6), (-43.8, -33.6), (-24, -33.6)); m.pp('scaffale', 'E', (-35.4, -22), (-35.4, -19)); m.p('divano', -18, -17.2, 'N')
    m.b(-6, -24, -3, -21, 0, .85, LEGNO_SCURO); m.b(1, -31, 2.2, -24, 0, 1, ACCIAIO); m.b(6, -22, 14, -20.8, 0, 1, ACCIAIO); m.pp('server', 'S', (12, -33.2), (13, -33.2), (19, -33.2), (20, -33.2)); m.cassa(16, -29.4, 1.3); m.b(18.6, -24.6, 21.6, -23.6, 0, 1.4, BIANCO)
    m.pp('scaffale', 'S', (36, -33.5), (40, -33.5)); m.p('scrivania', 28, -20, 'S'); m.pp('scaffale', 'O', (45.4, -22), (45.4, -19)); m.p('cassa', 24, -17.4)
    m.pp('scrivania', 'S', (-40, -28), (-20, -22), (-6, -28), (4, -22), (16, -28), (38, -24), y=3.5); m.pp('sedia', 'N', (-40, -26.8), (-6, -26.8), (16, -26.8), y=3.5); m.pp('scaffale', 'S', (-44, -33.5), (-12, -33.5), (6, -33.5), (40, -33.5), y=3.5); m.pp('divano', 'N', (-30, -17.2), (28, -17.2), y=3.5); m.pp('vaso_pianta', 0, (-24.8, -33), (9, -17), (45, -33), y=3.5)
    m.partenze('T', (-44.6, 2.6), (-43, 28), (-40, -28.6)); m.partenze('D', (38, 0), (37, -21), (36, 20))
    m.auto = 8
    m.oggetti(vita=[(-20, -19)], scudo=[(0, -20, 3.5)], munizioni=[(-12, -14), (16, -14), (-30, -14, 3.5), (30, -14, 3.5), (-8, 14), (28, 14), (-40, 30), (40, 32), (-17, 0), (14, 6)])
    return m


MAPPE = {f.__name__.replace('_', '-'): f for f in (casa_cqb, magazzino_cqb)}
