"""Tutti i suoni del gioco, montati da registrazioni vere (tools/audio/fonti, vedi CREDITI.md) piu' pochi strati calcolati.

Uso: python3 tools/audio/suoni.py [nome...]     (servono numpy, scipy, soundfile e ffmpeg)
Ogni ricetta somma strati `s(fonte, ...)`; `salva` porta il risultato al livello della tabella LIVELLI.
Chi sostituisce un suono a mano non deve rilanciare lo script su quel nome, altrimenti lo riscrive.
"""
import subprocess, sys, tempfile, zlib
from pathlib import Path
import numpy as np
import soundfile as sf
from scipy.ndimage import median_filter
from scipy.signal import butter, resample_poly, sosfilt

R = 48000
QUI = Path(__file__).resolve().parent
FONTI = QUI / 'fonti'
OUT = QUI.parents[1] / 'assets/audio'
CACHE, USATE = {}, set()
rng = np.random.default_rng(1)

# Volume massimo su 50 ms, in dB: decide chi si sente sopra chi.
LIVELLI = dict(
    sparo_piccozza=-24, sparo_schioppo=-14.5, sparo_doppiacanna=-13.5, sparo_sparachiodi=-20, sparo_perforatore=-21, sparo_lanciagranate=-18,
    sparo_lanciarazzi=-14.5, sparo_folgoratore=-21, sparo_raygun=-24, sparo_cecchino=-13.5, sparo_mp5k=-17.5, sparo_m4=-16,
    esplosione=-12.5, granata_esplosione=-12, flash=-12.5, bomba_esplosione=-9, fischio=-22, fumo=-22, fuoco=-20, esca=-20,
    granata_rimbalzo=-23, spoletta=-26, vetro_rotto=-17, muro_rotto=-16.5, impatto_muro=-23, impatto_metallo=-24, impatto_legno=-23, impatto_terra=-24,
    bossolo=-34, passo=-26, passo_metallo=-25, passo_legno=-26, passo_terra=-27, passo_ghiaia=-26, passo_neve=-27, passo_erba=-29, passo_moquette=-30,
    salto=-29, atterraggio=-23, scivolata=-24, cambio_arma=-27, raccolta=-26, ricarica_cecchino=-23, ricarica_mp5k=-24, ricarica_m4=-23, caduta=-23,
    colpito=-24, headshot=-20, uccisione=-22, danno=-20, conto=-25, via=-20, vittoria=-19, sconfitta=-20, round_vinto=-20, round_perso=-20, menu_click=-37,
    bomba_tasti=-23, bomba_innescata=-19, bomba_bip=-18, bomba_disinnescata=-19, ambiente=-41)


def db(x): return 10 ** (x / 20)
def filtro(x, tipo, f): return sosfilt(butter(2, np.clip(f, 20, R / 2 - 100), tipo, fs=R, output='sos'), x)


def leggi(nome):
    if nome not in CACHE:
        f = next(FONTI.glob(nome + '.*'))
        raw = subprocess.run(['ffmpeg', '-v', 'error', '-i', f, '-ac', '1', '-ar', str(R), '-f', 'f32le', '-'], capture_output=True, check=True).stdout
        x = np.frombuffer(raw, np.float32).astype(float)
        CACHE[nome] = x / (np.abs(x).max() + 1e-9)
    USATE.add(nome)
    return CACHE[nome].copy()


def attacco(x):
    """Toglie il silenzio iniziale: il colpo parte subito."""
    i = np.argmax(np.abs(x) > np.abs(x).max() * db(-26))
    return x[max(0, i - R // 500):]


def sfuma(x, dentro=.001, fuori=.03):
    x = x.copy(); a, b = min(len(x), int(dentro * R)), min(len(x), int(fuori * R))
    if a: x[:a] *= np.linspace(0, 1, a)
    if b: x[-b:] *= np.cos(np.linspace(0, np.pi / 2, b)) ** 2
    return x


def s(nome, gain=0, da=0, a=None, hp=None, lp=None, tono=1, cala=None, dentro=.001, fuori=.03, subito=True):
    """Uno strato: taglio in secondi, filtri, intonazione da nastro, `cala` = costante di decadimento, `gain` = picco in dB."""
    x = leggi(nome)[int(da * R):int(a * R) if a else None]
    if hp: x = filtro(x, 'highpass', hp)
    if lp: x = filtro(x, 'lowpass', lp)
    if subito: x = attacco(x)
    if abs(tono - 1) > 1e-3: x = resample_poly(x, int(round(1000 / tono)), 1000)
    if cala: x = x * np.exp(-np.arange(len(x)) / R / cala)
    return sfuma(x / (np.abs(x).max() + 1e-9), dentro, fuori) * db(gain)


def monta(durata, *strati, fuori=.05):
    """Strati (inizio, x) sommati in `durata` secondi."""
    y = np.zeros(int(durata * R))
    for t, x in strati:
        i = int(t * R); x = x[:max(0, len(y) - i)]; y[i:i + len(x)] += x
    return sfuma(y, 0, fuori)


def senza_fischi(x):
    """Toglie le note fisse (risonanze del poligono o del microfono) che restano in coda allo sparo."""
    c = x[len(x) // 5:]; S = np.abs(np.fft.rfft(c * np.hanning(len(c)))); F = np.fft.rfftfreq(len(c), 1 / R)
    k = max(3, int(300 / F[1])); fondo = median_filter(S, 2 * k + 1)
    for f in sorted({round(F[i] / 40) * 40 for i in np.flatnonzero((S > 6 * fondo) & (F > 500) & (F < 12000))}):
        x = sosfilt(butter(1, [f - 60, f + 60], 'bandstop', fs=R, output='sos'), x)
    return x


def satura(x, k): return np.tanh(x / np.abs(x).max() * k) / np.tanh(k)


def fruscio(d, basso, alto, cala=None):
    x = filtro(filtro(rng.normal(size=int(d * R)), 'highpass', basso), 'lowpass', alto)
    if cala: x *= np.exp(-np.arange(len(x)) / R / cala)
    return x / np.abs(x).max()


def coda(x, d, quanto, scuro, ritardo=.02):
    """Eco dell'ambiente: risposta di rumore che si spegne; `quanto` = dB sotto il picco del suono."""
    n = int(d * R); t = np.arange(n) / R
    ir = filtro(filtro(rng.normal(size=n), 'lowpass', scuro) * np.exp(-t / (d / 5)), 'highpass', 120)
    ir = np.concatenate([np.zeros(int(ritardo * R)), ir]); m = len(x) + len(ir)
    N = 1 << int(np.ceil(np.log2(m))); w = np.fft.irfft(np.fft.rfft(x, N) * np.fft.rfft(ir, N), N)[:m]
    w *= np.abs(x).max() / (np.abs(w).max() + 1e-9) * db(quanto)
    w[:len(x)] += x
    return w


def suono(freq, d, armoniche):
    t = np.arange(int(d * R)) / R
    x = sum(a * np.sin(2 * np.pi * freq * (k + 1) * t) for k, a in enumerate(armoniche))
    return sfuma(x / np.abs(x).max(), .003, .008)


def cicalino(freq, d):
    """Cicalino piezo dentro un guscio di plastica: quasi quadra, risonanza sui 3 kHz."""
    t = np.arange(int(d * R)) / R; x = np.tanh(4 * np.sin(2 * np.pi * freq * t))
    x = filtro(x, 'bandpass', [1200, 5200]) + .15 * filtro(x, 'lowpass', 900)
    return sfuma(x / np.abs(x).max(), .002, .012)


def tetto(x, cima=-1.5):
    """Limitatore morbido: tiene i picchi sotto `cima` senza toccare il resto."""
    c = db(cima); a = np.abs(x)
    return np.where(a > c * .7, np.sign(x) * (c * .7 + c * .3 * np.tanh((a - c * .7) / (c * .3))), x)


def forte(x):
    n = int(.05 * R); p = np.concatenate([[0], np.cumsum(x ** 2)])
    return 10 * np.log10(max((p[n:] - p[:-n]).max() if len(x) > n else p[-1], 1e-12) / n)


def salva(nome, x, livello):
    for _ in range(4): x = tetto(x * db(livello - forte(x)))
    sf.write(OUT / f'{nome}.wav', sfuma(x, .0005, .01), R, subtype='PCM_16')


# ================================================================ ricette: ogni funzione genera una o piu' varianti
def sparo_m4():
    for i in (1, 2, 3):
        x = monta(.95, (0, s(f'556_fuori_{i}', 0, hp=180)), (0, s(f'556_dentro_{i}', -1, tono=.97 + .02 * i)), (0, s('garand', -9, hp=250, cala=.25)), (.03, s('otturatore', -22, da=1.66, a=1.95, hp=1500)))
        yield satura(senza_fischi(coda(senza_fischi(x), 1.0, -21, 3000)), 1.5)[:int(.95 * R)]


def sparo_mp5k():
    for i, t in enumerate((1.0, 1.03, .975)):
        x = monta(.6, (0, s('mp5', 0, tono=t)), (0, s('pistola_mitra', -3, a=.5, tono=1.12 * t, cala=.13)), (0, s('spari_22', -6, da=(0, .72, 1.08)[i], a=(.35, 1.05, 1.4)[i], tono=.9)))
        yield satura(coda(senza_fischi(x), .7, -23, 3500), 1.4)[:int(.6 * R)]


def sparo_cecchino():
    for t in (1.0, .96):
        colpo = monta(1.5, (0, s('awp', 0, tono=.95 * t, cala=.5)), (0, s('garand', -2, tono=.86 * t)), (0, s('556_dentro_2', 0, tono=.7 * t, lp=900)), (0, s('556_fuori_1', -3, tono=.85 * t)))
        colpo = satura(coda(senza_fischi(colpo), 1.6, -15, 2200, .05), 1.8)
        # la manetta si alza a 0,22 s, arretra a 0,36, torna a 0,62 e si chiude a 0,82: gli stessi tempi dell'animazione
        manetta = monta(1.5, (.24, s('scatto', -6)), (.38, s('carrello', 0, a=.26)), (.63, s('carrello', -1, da=.24, tono=.94)), (.84, s('ricarica_beretta_2', -1, da=.90, a=1.2)))
        yield monta(1.5, (0, colpo), (0, manetta * db(-17)), fuori=.2)


def sparo_schioppo():
    for t in (1.0, 1.04):
        colpo = satura(monta(1.3, (0, s('fucile_a_pompa', 0, a=1.3, tono=t, cala=.35)), (0, s('556_dentro_1', -2, tono=.75, lp=1200)), (0, fruscio(.06, 800, 9000, .012) * .5)), 1.5)
        pompa = monta(1.3, (.13, s('pompa', 0, a=.16)), (.31, s('pompa', 0, da=.16, tono=.96)))
        yield monta(1.3, (0, colpo), (0, pompa * db(-12)), fuori=.25)


def sparo_doppiacanna():
    for t in (.9, .87):
        x = monta(1.5, (0, s('fucile_a_pompa', 0, a=1.6, tono=t, cala=.45)), (.012, s('fucile_a_pompa', -3, a=1.2, tono=t * 1.05, cala=.3)), (0, s('deagle', -3, tono=.8)), (0, s('556_dentro_3', 0, tono=.62, lp=700)))
        yield satura(coda(x, 1.3, -17, 2000, .04), 1.8)[:int(1.5 * R)]


def sparo_sparachiodi():
    # aria compressa, pistone, scarico
    for t in (1.0, 1.05, .96):
        yield satura(monta(.2, (0, s('aria_compressa', 0, a=.3, tono=1.5 * t, cala=.05)), (0, s('scatto', -3, tono=.8 * t)), (.012, s('metallo_1', -11, tono=1.7 * t, cala=.03)), (.03, fruscio(.15, 2500, 12000, .04) * .28)), 1.6)


def sparo_perforatore():
    # un colpo di tassellatore: motore + martello; ripetuto dieci volte al secondo diventa il rumore continuo
    for i, t in enumerate((1.0, 1.03, .97)):
        motore = s('trapano', 0, da=.12 + .11 * i, a=.32 + .11 * i, tono=t, dentro=.02, fuori=.08, subito=False)
        yield monta(.2, (0, motore), (0, s(f'cemento_{i + 1}', 1, tono=.9)), (0, s('metallo_2', -13, tono=1.3, cala=.04)), fuori=.08)


def sparo_lanciagranate():
    for t in (1.0, .95):
        yield satura(monta(.6, (0, s('lanciagranate', 0, tono=t)), (0, s('556_dentro_1', -4, tono=.7, lp=500)), (.004, fruscio(.12, 300, 3000, .035) * .4), (.13, s('leva_1', -15)), (.24, s('scatto', -17, tono=.7))), 1.7)


def sparo_lanciarazzi():
    yield satura(monta(2.0, (0, s('razzo', 0, a=2.2, cala=.8)), (0, s('556_dentro_2', -3, tono=.6, lp=600)), (.02, s('fiamma', -10, tono=1.6, hp=200))), 1.8)


def scarica(d, seme, passo=.01):
    """Arco elettrico: scoppi irregolari a 100 Hz su un crepitio largo."""
    g = np.random.default_rng(seme); x = np.zeros(int(d * R)); t = 0
    while t < d - .004:
        n = int(g.uniform(.0008, .003) * R); b = g.normal(size=n) * np.exp(-np.arange(n) / (n / 3)) * g.uniform(.25, 1)
        i = int(t * R); b = b[:len(x) - i]; x[i:i + len(b)] += b
        t += passo * g.choice([.5, 1, 1, 1.5]) * g.uniform(.8, 1.2)
    y = filtro(x, 'bandpass', [900, 9000]) + .8 * filtro(x, 'bandpass', [150, 500])
    return y / np.abs(y).max()


def sparo_folgoratore():
    for i in range(3):
        yield monta(.22, (0, scarica(.2, 10 + i)), (0, suono(100, .22, (1, .7, .5, .4, .3, .2, .15)) * .18), (0, s('cannello', -14, da=.05 + .1 * i, a=.27 + .1 * i, hp=1500, subito=False, dentro=.01)), fuori=.06)


def sparo_raygun():
    # taglierina laser: alimentatore a 120 Hz, ventola e materiale che frigge; dura il doppio dell'intervallo, cosi' si salda
    n = int(.24 * R); w = np.sin(np.linspace(0, np.pi, n)) ** 2
    for i in range(2):
        yield monta(.24, (0, suono(120, .24, (.5, 1, .4, .6, .2, .4, .1, .3)) * .5), (0, s('cannello', -4, da=.02 + .12 * i, a=.27 + .12 * i, hp=700, subito=False, dentro=0, fuori=0)), (0, .25 * scarica(.24, 40 + i, .006)), fuori=0)[:n] * w


def sparo_piccozza():
    for i, t in enumerate((1.0, .92, 1.08)):
        yield monta(.34, (0, s('fendente', 0, tono=.8 * t, subito=False, fuori=.08)), (.02, s(f'pugno_vuoto_{i + 1}', -8, tono=.8)), (0, s('stoffa', -16, a=.25)))


def scoppio(durata, tono, testa=0):
    return monta(durata, (0, s('scoppio_1', 0, tono=tono)), (0, s('scoppio_grande', -4, tono=1.25 * tono)), (0, s('556_fuori_1', testa - 3, tono=.6)), (0, s('scoppio_piccolo', testa - 2, tono=.8)), (0, fruscio(.5, 700, 9000, .07) * db(testa - 7)), (0, s('razzo', testa - 9, a=.9, hp=500, cala=.2)))


def detriti(gain, t=1): return s('mattoni', gain, hp=900, tono=t, dentro=.05, fuori=.3)


def esplosione():
    for t in (1.0, .92):
        yield satura(coda(monta(2.0, (0, scoppio(2.0, t)), (.28, detriti(-19, t)), (.5, s('ghiaia_2', -24, hp=1200)), fuori=.5), 1.6, -18, 1500, .06), 2)[:int(2.6 * R)]


def granata_esplosione():
    for t in (1.12, 1.05):
        yield satura(coda(monta(2.2, (0, scoppio(2.2, t, 2)), (0, s('razzo', -8, a=.5, hp=300)), (.2, detriti(-17, 1.15)), (.45, s('ghiaia_3', -22, hp=1500)), (.12, s('metallo_1', -26, tono=1.6)), fuori=.5), 1.8, -17, 1700, .07), 2.2)[:int(2.8 * R)]


def bomba_esplosione():
    x = monta(5.0, (0, s('scoppio_enorme', 0, tono=.95)), (0, s('scoppio_1', 0, tono=.75)), (0, s('scoppio_grande', -2, tono=.8)), (0, s('556_fuori_1', -2, tono=.45)), (.35, detriti(-16, .8)), (.8, detriti(-19)), (1.4, s('vetrina', -24, tono=.9)), (.25, s('razzo', -9, tono=.7)), fuori=2)
    yield satura(coda(x, 3, -14, 1100, .09), 2.4)[:int(6 * R)]


def flash():
    for t in (1.0, 1.06):
        yield satura(coda(senza_fischi(monta(1.6, (0, s('scoppio_flash', 0, tono=1.15 * t, cala=.6)), (0, s('556_fuori_3', 2, tono=.9)), (0, s('spari_22', -1, a=.4, tono=.7)), (0, fruscio(.2, 1500, 12000, .03) * .7))), 1.6, -14, 4000, .04), 2.4)[:int(2.0 * R)]


def fischio():
    # acufene: poche frequenze alte e vicine, che battono e si spengono
    n = int(4.5 * R); t = np.arange(n) / R
    x = sum(a * np.sin(2 * np.pi * f * t + p) for f, a, p in ((5870, 1, 0), (5883, .5, 1), (7310, .35, 2), (3950, .18, 3), (9200, .12, 1)))
    yield sfuma(x * np.minimum(1, t / .08) * np.exp(-t / 1.7) * (1 + .06 * np.sin(2 * np.pi * 3.1 * t)) + .2 * filtro(rng.normal(size=n), 'bandpass', [3000, 8000]) * np.exp(-t / .5), .01, .6)


def fumo():
    getto = s('gas', 0, da=.5, a=5.6, dentro=.01, fuori=1.8, subito=False); t = np.arange(len(getto)) / R
    yield monta(5, (0, s('scoppio_piccolo', -4, tono=1.7)), (0, s('scatto', -4)), (.03, getto * (.35 + .65 * np.exp(-t / 1.4))), fuori=1.2)


def fuoco():
    letto = s('falo', 0, da=1, a=7, subito=False, dentro=.4, fuori=1.4); vivo = s('falo', -3, da=6, a=12, subito=False, dentro=.2, fuori=1.4, hp=500)
    yield monta(6.2, (0, s('vetro_2', -3)), (.02, s('fiamma', 2, tono=1.25)), (.05, letto), (.1, vivo), (0, s('scoppio_flash', -9, lp=500, a=.8)), fuori=1.4)


def esca(): yield monta(.7, (0, s('fiammifero', 0, a=.7)), (0, s('scatto', -5)))


def granata_rimbalzo():
    for i in (1, 2, 3):
        yield monta(.4, (0, s(f'metallo_{i}', 0, tono=1.5 + .1 * i, cala=.05)), (0, s(f'cemento_{i}', -3)), (.11, s(f'metallo_{i}', -14, tono=1.7, cala=.03)), (.17, s(f'cemento_{i}', -18, tono=1.2)))


def spoletta():
    yield monta(.62, (0, s('scatto', -4, tono=1.2)), (.05, s('leva_2', -8, tono=1.5, hp=1200)), (.16, s('lancio', 0, a=.5, hp=200)), (.2, s('metallo_2', -22, tono=2.4, cala=.05)))


def vetro_rotto():
    for a, b, t in (('vetro_1', 'vetro_colpo_1', 1), ('vetro_2', 'vetro_colpo_2', 1), ('vetro_4', 'vetro_colpo_1', .95), ('vetrina', 'vetro_colpo_2', 1.05)):
        yield monta(1.5, (0, s(a, 0, hp=250, tono=t)), (0, s(b, -4, tono=1.1)), (.16, s('vetro_3', -11, hp=900)), fuori=.3)


def muro_rotto():
    for i, t in enumerate((1.0, .9, 1.1)):
        yield satura(monta(1.2, (0, s('muro', -1, tono=t, hp=90)), (0, s('mattoni', 0, tono=t)), (0, s('legno_rotto', -5, tono=1.1 * t)), (.3, s(f'ghiaia_{i + 1}', -13)), fuori=.3), 1.8)


def impatto_muro():
    for i in (1, 2, 3, 4):
        yield monta(.42, (0, s(f'cemento_{i}', 0)), (0, fruscio(.05, 1500, 9000, .01) * .5), (.03, s('mattoni', -13, da=.1 * i, a=.1 * i + .33, hp=1200, tono=1.2, subito=False, dentro=.01, fuori=.15)))


def impatto_metallo():
    for i in (1, 2, 3, 4): yield monta(.55, (0, s(f'metallo_{i}', 0, tono=1 + .07 * i, cala=.12, a=.6)), (0, fruscio(.03, 2500, 12000, .006) * .7))


def impatto_legno():
    for i, f in enumerate(('ascia_1', 'ascia_2', 'legno_rotto')): yield monta(.35, (0, s(f, 0, a=.35, cala=.09, hp=120)), (.01, s('stecca', -8, tono=1.1 + .1 * i, a=.3)))


def impatto_terra():
    for i in (1, 2, 3): yield monta(.35, (0, s(f'terra_{i}', 0, tono=.85, cala=.1)), (0, s('tonfo', -5, tono=1.4, cala=.05)), (.02, s(f'ghiaia_{i}', -12, cala=.1)))


def bossolo():
    x = leggi('bossoli'); a = np.abs(filtro(x, 'highpass', 3000)); n = int(.004 * R); e = a[:len(a) // n * n].reshape(-1, n).max(1); i, fatti = 0, 0
    while fatti < 5 and i < len(e) - 100:
        if e[i] > .25 * e.max():
            k = max(0, i * n - 60); yield sfuma(x[k:k + int(.36 * R)], .0005, .15); fatti += 1; i += 60
        i += 1


def passo():
    # stivale sul cemento: tacco, suola, un po' di polvere
    for i in range(6):
        yield monta(.3, (0, s(f'pavimento_{i % 5 + 2}', 0, tono=(1.12, 1.05, 1.18, 1.0, 1.1, 1.22)[i], cala=.06, hp=90)), (0, s(f'roccia_{i % 4 + 1}', -4, hp=150, cala=.12)), (.035, s(f'ghiaia_{i % 3 + 1}', -17, hp=1500, cala=.06)), fuori=.08)


def passi(fonti, durata, **k):
    for i, f in enumerate(fonti): yield monta(durata, (0, s(f, 0, **k)), (0, s('stoffa', -27, da=.03 * i, a=.03 * i + .2, subito=False, dentro=.02)), fuori=.08)


def passo_metallo(): yield from passi([f'lamiera_{i}' for i in range(1, 6)], .34, hp=110)
def passo_terra(): yield from passi([f'terra_{i}' for i in range(1, 7)], .32, hp=70)
def passo_ghiaia(): yield from passi([f'ghiaia_{i}' for i in range(1, 6)], .36, cala=.16)
def passo_neve(): yield from passi([f'neve_{i}' for i in range(5)], .26, a=.2, hp=90, fuori=.05)


def passo_legno():
    for i in range(1, 6): yield monta(.32, (0, s(f'pavimento_{i + 1}', 0, tono=.92, cala=.1)), (0, s('stecca', -13, lp=1500, tono=.9 + .04 * i, a=.2)), fuori=.08)


def passo_erba():
    for i in range(5): yield monta(.34, (0, s(f'erba_{i}', 0, a=.25, tono=1.05, hp=70)), (.01, s(f'erba_alta_{i % 3 + 1}', -11, hp=700, dentro=.03, a=.35)), fuori=.1)


def passo_moquette():
    for i in range(1, 5): yield monta(.26, (0, s(f'erba_{i}', 0, a=.2, lp=1500, hp=60)), (0, s('stoffa', -9, da=.04 * i, a=.04 * i + .2, subito=False, dentro=.01)), fuori=.08)


def salto():
    for i in (1, 2): yield monta(.36, (0, s('stoffa', 0, a=.35, tono=1.1)), (0, s(f'roccia_{i}', -3, hp=150)), (.01, s('ghiaia_1', -14, hp=1200, cala=.06)), (.05, s('fibbia', -16, tono=1.2)))


def atterraggio():
    for i in (1, 2, 3):
        yield monta(.42, (0, s(f'pavimento_{i + 1}', 0, tono=.82)), (.022, s(f'pavimento_{i + 2}', -3, tono=.88)), (0, s('tonfo', -1, cala=.08)), (.01, s(f'ghiaia_{i}', -13, hp=900)), (.03, s('stoffa', -9, a=.3)), (.04, s('fibbia', -15)))


def scivolata():
    for t in (1.0, 1.1): yield monta(.95, (0, s('badile', 0, a=.62, tono=1.15 * t, hp=250, dentro=.02, fuori=.25)), (0, s('ghiaia_4', -4, tono=.8)), (.05, s('stoffa', -3, tono=.6)), (0, s('tonfo', -5, cala=.08)), fuori=.45)


def cambio_arma():
    yield monta(.45, (0, s('stoffa', -2, a=.4)), (.09, s('leva_1', -3)), (.2, s('fibbia', -9)), (.24, s('scatto', -12, tono=.8)))
    yield monta(.45, (0, s('stoffa', -2, a=.4, tono=1.1)), (.11, s('leva_2', -3)), (.22, s('scatto', -10, tono=.9)))


def raccolta(): yield monta(.5, (0, s('stoffa', -4, a=.3)), (.03, s('otturatore', 0, da=.12, a=.42)), (.24, s('scatto', -8, tono=.85)))


def ricarica_m4():
    # 2,3 s: fuori il caricatore a 0,35, dentro a 1,4, colpetto a 1,66, sgancio dell'otturatore a 1,86
    yield monta(2.25, (.02, s('stoffa', -12, a=.4)), (.34, s('otturatore', -2, da=.1, a=.42)), (.6, s('stoffa', -13, tono=.8)), (1.32, s('otturatore', 0, da=.74, a=1.16)), (1.66, s('ricarica_beretta_2', -6, da=.62, a=.86, tono=.85)), (1.86, s('otturatore', 0, da=1.93, a=2.3)))


def ricarica_mp5k():
    # 2,0 s
    yield monta(1.95, (.02, s('stoffa', -12, a=.4)), (.3, s('ricarica_beretta_1', -2, da=.02, a=.3)), (.55, s('stoffa', -14, tono=.9)), (1.16, s('otturatore', -1, da=.78, a=1.1, tono=1.12)), (1.42, s('ricarica_beretta_2', -5, da=.62, a=.86)), (1.6, s('ricarica_beretta_2', 0, da=.9, a=1.22)))


def ricarica_cecchino():
    # 2,8 s: caricatore da cinque e otturatore di un vero fucile a ripetizione
    yield monta(2.75, (.02, s('stoffa', -13, a=.4)), (.15, s('ricarica_fucile', 0, da=.02, subito=False, tono=1.08, fuori=.1)))


def caduta():
    # un corpo che cade, con l'equipaggiamento
    for f in ('corpo_1', 'corpo_2'): yield monta(.85, (0, s(f, 0)), (.05, s('stoffa', -6)), (.09, s('fibbia', -12)), (.2, s('tonfo', -5, tono=1.2, cala=.1)), (.27, s('leva_2', -13, tono=.8)), fuori=.2)


def colpito():
    for i in (1, 2, 3): yield monta(.16, (0, s(f'carne_{i}', 0, hp=120, cala=.05)), (0, s('scatto', -8, tono=1.3)))


def headshot():
    for i in (2, 3): yield monta(.5, (0, s(f'metallo_{i}', 0, tono=1.9, cala=.09, hp=900)), (0, s('carne_3', -1, hp=150)), (0, s('scatto', -6)))


def uccisione(): yield monta(.6, (0, s('corpo_2', 0, lp=2500, cala=.15)), (0, s('scatto', -9, tono=.7)), (.07, s('scatto', -8, tono=.95)))


def danno():
    for i in (1, 2, 3, 4): yield monta(.55, (0, s(f'carne_{(i - 1) % 3 + 1}', 0, hp=60, cala=.1)), (.03, s(f'gemito_{i}', -3, tono=.94)))


def tamburi(colpi, durata, cupo=1): return coda(monta(durata, *[(t, s(f'tamburo_{k}', g, tono=cupo)) for t, k, g in colpi]), 1.8, -12, 2200, .03)


def conto(): yield monta(.2, (0, s('scatto', 0, tono=.6)), (0, s('stecca', -2, a=.12, lp=3000)))
def via(): yield monta(1.0, (0, s('tamburo_1', 0)), (0, s('carrello', -8)), (0, s('scoppio_flash', -10, lp=1500, a=.8)), fuori=.3)
def vittoria(): yield tamburi([(0, 1, -3), (.19, 1, -5), (.38, 2, 0), (.38, 3, 0)], 1.8)[:int(2.4 * R)]
def sconfitta(): yield tamburi([(0, 3, -6), (0, 2, 0), (.55, 3, -8), (.55, 1, -4)], 1.8, .8)[:int(2.6 * R)]
def round_vinto(): yield tamburi([(0, 1, -3), (.16, 2, 0)], 1.0)[:int(1.6 * R)]
def round_perso(): yield tamburi([(0, 3, -8), (0, 2, 0)], 1.0, .85)[:int(1.6 * R)]
def menu_click(): yield monta(.07, (0, s('interruttore', 0, a=.07)))


def tasto(f): return monta(.13, (0, cicalino(f, .07)), (0, s('interruttore', -9)))
def bomba_tasti(): yield monta(1.5, *[(t, tasto(2350)) for t in (.05, .22, .41, .56, .78, .93, 1.1)])
def bomba_innescata(): yield monta(1.1, (0, s('leva_1', -5, tono=.8)), (.1, cicalino(2350, .09)), (.28, cicalino(2350, .09)), (.46, cicalino(2950, .42)))
def bomba_bip(): yield cicalino(2700, .085)
def bomba_disinnescata(): yield monta(1.1, (0, s('forbici', 2)), (.03, s('scatto', -3)), (.3, cicalino(2950, .08)), (.42, cicalino(2350, .08)), (.54, cicalino(1850, .3)), (.95, s('interruttore', -8)))


def ambienti():
    """Sottofondi in ripetizione, stereo: due punti diversi della stessa registrazione nei due orecchi."""
    ricette = dict(giorno=[('amb_primavera', 0)], tramonto=[('amb_autunno', 0), ('amb_estate', -5)], nuvoloso=[('amb_nuvole', 0)], neve=[('amb_neve', 0)], notte=[('amb_notte', 0)], interno=[('amb_interno', 0), ('amb_sotterraneo', -4)])
    n, g = 20 * R, 3 * R
    k = np.sqrt(np.linspace(0, 1, g))
    for nome, strati in ricette.items():
        canali = []
        for lato in (0, 1):
            y = np.zeros(n)
            for f, db_ in strati:
                x = filtro(leggi(f), 'highpass', 90)
                x = np.concatenate([x, x, x])[int(lato * 6.7 * R):][:n + g]
                # la fine sfuma nell'inizio: la ripetizione non si sente
                z = x[:n].copy(); z[:g] = z[:g] * k + x[n:n + g] * k[::-1]
                y += z / np.sqrt((z ** 2).mean()) * db(db_)
            canali.append(y)
        y = np.stack([canali[0] + .35 * canali[1], canali[1] + .35 * canali[0]], 1)
        y = tetto(y * db(LIVELLI['ambiente']) / np.sqrt((y ** 2).mean()), -12)
        with tempfile.TemporaryDirectory() as d:
            sf.write(f'{d}/a.wav', y, R)
            subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', f'{d}/a.wav', '-c:a', 'libvorbis', '-q:a', '3', str(OUT / f'ambiente_{nome}.ogg')], check=True)


def main(nomi):
    for nome in nomi or [n for n in LIVELLI if n != 'ambiente']:
        rng.bit_generator.state = np.random.default_rng(zlib.crc32(nome.encode())).bit_generator.state
        varianti = list(globals()[nome]())
        for f in OUT.glob(f'{nome}*.wav'):
            base, _, n = f.stem.rpartition('_')
            if f.stem == nome or base == nome and n.isdigit(): f.unlink()
        for i, x in enumerate(varianti): salva(nome if len(varianti) == 1 else f'{nome}_{i + 1}', x, LIVELLI[nome])
    if not nomi:
        ambienti()
        inutili = {f.stem for f in FONTI.iterdir() if f.suffix != '.md'} - USATE
        if inutili: print('fonti non usate:', *sorted(inutili))


if __name__ == '__main__': main(sys.argv[1:])
