//! Mappe testuali, in blocchi da 32 unità: "b|r x y z largh alt prof", "s x z" (spawn).
use crate::physics::Brush;
use macroquad::prelude::*;

pub const BUILTIN: [(&str, &str); 25] = [
    ("Palestra (surf)", "v;b -52 -14 -40 104 1 80;b -53 -14 -40 1 32 80;b 52 -14 -40 1 32 80;b -52 -14 -41 104 32 1;b -52 -14 40 104 32 1;r -48 0 -30 96 14 8;r -48 0 -10 96 14 8;r -48 0 10 96 14 8;r -48 0 30 96 14 8;s -42 15 -29;s 42 15 -9;s -42 15 11;s 42 15 31"),
    ("Bastione", "b -8 0 -8 16 4 16;b -2 4 -2 4 3 4;b -3 0 -14 6 1 2;b -3 0 12 6 1 2;b -14 0 -3 2 1 6;b 12 0 -3 2 1 6;b -3 0 -12 6 2 2;b -3 0 10 6 2 2;b -12 0 -3 2 2 6;b 10 0 -3 2 2 6;b -3 0 -10 6 3 2;b -3 0 8 6 3 2;b -10 0 -3 2 3 6;b 8 0 -3 2 3 6;b -26 0 -26 6 3 6;b -26 0 20 6 3 6;b 20 0 -26 6 3 6;b 20 0 20 6 3 6;b -30 0 -20 2 6 12;b -30 0 8 2 6 12;b 28 0 -20 2 6 12;b 28 0 8 2 6 12;s -34 -34;s 34 34;s -34 34;s 34 -34;s 0 30;s 0 -30"),
    ("Anello", "b -3 0 -3 6 10 6;b -19 0 -20 14 6 2;b -19 0 18 14 6 2;b 5 0 -20 14 6 2;b 5 0 18 14 6 2;b -20 0 -18 2 6 13;b -20 0 5 2 6 13;b 18 0 -18 2 6 13;b 18 0 5 2 6 13;b -13 0 -13 3 2 3;b -13 0 10 3 2 3;b 10 0 -13 3 2 3;b 10 0 10 3 2 3;b -32 0 -32 5 4 5;b -32 0 27 5 4 5;b 27 0 -32 5 4 5;b 27 0 27 5 4 5;s -34 -34;s 34 34;s -34 34;s 34 -34;s 0 28;s 28 0;s -28 0"),
    ("Quattro Torri", "b -30 0 -30 8 5 8;b -30 0 22 8 5 8;b 22 0 -30 8 5 8;b 22 0 22 8 5 8;b -16 0 -28 2 1 4;b -16 0 24 2 1 4;b 14 0 -28 2 1 4;b 14 0 24 2 1 4;b -18 0 -28 2 2 4;b -18 0 24 2 2 4;b 16 0 -28 2 2 4;b 16 0 24 2 2 4;b -20 0 -28 2 3 4;b -20 0 24 2 3 4;b 18 0 -28 2 3 4;b 18 0 24 2 3 4;b -22 0 -28 2 4 4;b -22 0 24 2 4 4;b 20 0 -28 2 4 4;b 20 0 24 2 4 4;b -12 0 -1 24 3 2;b -1 0 -12 2 3 11;b -1 0 1 2 3 11;s -34 -34;s 34 34;s -34 34;s 34 -34;s 0 30;s 30 0;s -30 0;s 0 -30"),
    ("Trincee", "b -34 0 -24 18 3 2;b -8 0 -24 10 2 2;b 12 0 -24 18 3 2;b -28 0 -12 18 3 2;b -2 0 -12 10 2 2;b 18 0 -12 18 3 2;b -34 0 12 18 3 2;b -8 0 12 10 2 2;b 12 0 12 18 3 2;b -28 0 24 18 3 2;b -2 0 24 10 2 2;b 18 0 24 18 3 2;b -6 3 -4 12 1 8;b -12 0 -3 2 1 6;b -10 0 -3 2 2 6;b -8 0 -3 2 3 6;b 10 0 -3 2 1 6;b 8 0 -3 2 2 6;b 6 0 -3 2 3 6;s -34 -34;s 34 34;s -34 34;s 34 -34;s 0 -30;s 0 30;s -30 0;s 30 0"),
    ("Fonderia", "b -40 0 -14 22 6 2;b -10 0 -14 16 6 2;b 16 0 -14 24 6 2;b -4 0 -4 8 3 4;b -24 0 -24 3 3 3;b 20 0 -24 3 3 3;b -30 0 -6 3 3 3;b 8 0 -28 2 5 10;b -36 0 -6 8 4 6;b -36 0 -12 8 1 2;b -36 0 -10 8 2 2;b -36 0 -8 8 3 2;b 18 0 12 22 6 2;b -6 0 12 16 6 2;b -40 0 12 24 6 2;b -4 0 0 8 3 4;b 21 0 21 3 3 3;b -23 0 21 3 3 3;b 27 0 3 3 3 3;b -10 0 18 2 5 10;b 28 0 0 8 4 6;b 28 0 10 8 1 2;b 28 0 8 8 2 2;b 28 0 6 8 3 2;s -34 -34;s 34 34;s -34 34;s 34 -34;s 0 -37;s 0 36"),
    ("Acquedotto", "b -14 0 -40 2 6 24;b -14 0 -8 2 6 8;b 12 0 -30 2 6 30;b -30 0 -20 3 3 3;b -24 0 -6 4 2 4;b 20 0 -22 4 4 4;b -4 0 -18 8 2 2;b -6 0 -5 12 3 5;b -6 0 -9 12 1 2;b -6 0 -7 12 2 2;b 12 0 16 2 6 24;b 12 0 0 2 6 8;b -14 0 0 2 6 30;b 27 0 17 3 3 3;b 20 0 2 4 2 4;b -24 0 18 4 4 4;b -4 0 16 8 2 2;b -6 0 0 12 3 5;b -6 0 7 12 1 2;b -6 0 5 12 2 2;s -34 -34;s 34 34;s -34 34;s 34 -34;s 0 -37;s 0 36"),
    ("Bazar", "b -32 0 -24 14 5 8;b -10 0 -24 8 5 8;b 6 0 -28 12 5 10;b 24 0 -24 10 5 6;b -28 0 -8 8 5 4;b 14 0 -10 12 5 4;b -4 0 -8 3 3 3;b 1 0 -32 2 2 2;b -38 0 -14 2 3 2;b 18 0 16 14 5 8;b 2 0 16 8 5 8;b -18 0 18 12 5 10;b -34 0 18 10 5 6;b 20 0 4 8 5 4;b -26 0 6 12 5 4;b 1 0 5 3 3 3;b -3 0 30 2 2 2;b 36 0 12 2 3 2;s -34 -34;s 34 34;s -34 34;s 34 -34;s 0 -37;s 0 36"),
    ("Cantiere", "b -24 0 -22 1 8 14;b -24 0 -22 12 8 1;b 20 0 -30 14 4 1;b -8 0 -20 4 4 4;b 4 0 -14 2 2 2;b 10 0 -22 5 2 5;b -2 0 -2 4 8 2;b 16 0 -12 10 5 8;b 8 0 -12 2 1 8;b 10 0 -12 2 2 8;b 12 0 -12 2 3 8;b 14 0 -12 2 4 8;b -36 0 -4 6 3 4;b -36 0 -8 6 1 2;b -36 0 -6 6 2 2;b 23 0 8 1 8 14;b 12 0 21 12 8 1;b -34 0 29 14 4 1;b 4 0 16 4 4 4;b -6 0 12 2 2 2;b -15 0 17 5 2 5;b -2 0 0 4 8 2;b -26 0 4 10 5 8;b -10 0 4 2 1 8;b -12 0 4 2 2 8;b -14 0 4 2 3 8;b -16 0 4 2 4 8;b 30 0 0 6 3 4;b 30 0 6 6 1 2;b 30 0 4 6 2 2;s -34 -34;s 34 34;s -34 34;s 34 -34;s 0 -37;s 0 36"),
    ("Ghiacciaia", "b -22 0 -22 6 7 6;b 16 0 -22 6 7 6;b -40 0 -8 16 4 2;b 24 0 -8 16 4 2;b -10 0 -12 20 2 2;b -2 0 -28 4 3 4;b -14 0 -3 2 5 3;b -32 0 -24 3 3 3;b -6 0 -4 12 4 4;b -12 0 -4 2 1 4;b -10 0 -4 2 2 4;b -8 0 -4 2 3 4;b 16 0 16 6 7 6;b -22 0 16 6 7 6;b 24 0 6 16 4 2;b -40 0 6 16 4 2;b -10 0 10 20 2 2;b -2 0 24 4 3 4;b 12 0 0 2 5 3;b 29 0 21 3 3 3;b -6 0 0 12 4 4;b 10 0 0 2 1 4;b 8 0 0 2 2 4;b 6 0 0 2 3 4;s -34 -34;s 34 34;s -34 34;s 34 -34;s 0 -37;s 0 36"),
    ("Dogana", "b -18 0 -34 2 5 20;b 16 0 -34 2 5 20;b -18 0 -6 2 5 6;b 16 0 -6 2 5 6;b -10 0 -18 8 3 2;b 4 0 -18 8 3 2;b -30 0 -16 4 3 4;b 26 0 -16 4 3 4;b -2 0 -7 4 3 4;b -36 0 -28 6 2 2;b 16 0 14 2 5 20;b -18 0 14 2 5 20;b 16 0 0 2 5 6;b -18 0 0 2 5 6;b 2 0 16 8 3 2;b -12 0 16 8 3 2;b 26 0 12 4 3 4;b -30 0 12 4 3 4;b -2 0 3 4 3 4;b 30 0 26 6 2 2;s -34 -34;s 34 34;s -34 34;s 34 -34;s 0 -37;s 0 36"),
    ("Osservatorio", "b -6 0 -6 12 5 6;b -6 0 -14 12 1 2;b -6 0 -12 12 2 2;b -6 0 -10 12 3 2;b -6 0 -8 12 4 2;b -22 0 -22 5 6 5;b 17 0 -22 5 6 5;b -30 0 -4 4 3 4;b -14 0 -30 3 2 3;b 11 0 -30 3 2 3;b -40 0 -16 12 4 2;b 28 0 -16 12 4 2;b -6 0 0 12 5 6;b -6 0 12 12 1 2;b -6 0 10 12 2 2;b -6 0 8 12 3 2;b -6 0 6 12 4 2;b 17 0 17 5 6 5;b -22 0 17 5 6 5;b 26 0 0 4 3 4;b 11 0 27 3 2 3;b -14 0 27 3 2 3;b 28 0 14 12 4 2;b -40 0 14 12 4 2;s -34 -34;s 34 34;s -34 34;s 34 -34;s 0 -37;s 0 36"),
    ("Cisterna", "b -28 0 -28 20 4 2;b 8 0 -28 20 4 2;b -28 0 -26 2 4 16;b 26 0 -26 2 4 16;b -16 0 -14 6 2 6;b 10 0 -14 6 2 6;b -2 0 -20 4 6 4;b -8 0 -4 2 8 4;b -38 0 -8 2 3 2;b 8 0 26 20 4 2;b -28 0 26 20 4 2;b 26 0 10 2 4 16;b -28 0 10 2 4 16;b 10 0 8 6 2 6;b -16 0 8 6 2 6;b -2 0 16 4 6 4;b 6 0 0 2 8 4;b 36 0 6 2 3 2;s -34 -34;s 34 34;s -34 34;s 34 -34;s 0 -37;s 0 36"),
    ("Scalo Merci", "b -30 0 -28 4 4 12;b -18 0 -24 4 3 14;b -6 0 -30 4 4 12;b 6 0 -22 4 3 14;b 18 0 -28 4 4 12;b 30 0 -22 4 3 12;b -28 0 -6 14 3 4;b 12 0 -4 14 3 4;b -2 0 -6 4 2 4;b 26 0 16 4 4 12;b 14 0 10 4 3 14;b 2 0 18 4 4 12;b -10 0 8 4 3 14;b -22 0 16 4 4 12;b -34 0 10 4 3 12;b 14 0 2 14 3 4;b -26 0 0 14 3 4;b -2 0 2 4 2 4;s -34 -34;s 34 34;s -34 34;s 34 -34;s 0 -37;s 0 36"),
    ("Monastero", "b -24 0 -24 18 7 2;b 6 0 -24 18 7 2;b -24 0 -22 2 7 10;b 22 0 -22 2 7 10;b -14 0 -14 2 6 2;b 12 0 -14 2 6 2;b -3 0 -32 6 2 6;b -36 0 -10 8 3 2;b 28 0 -10 8 3 2;b -4 0 -4 8 2 4;b -4 0 -6 8 1 2;b 6 0 22 18 7 2;b -24 0 22 18 7 2;b 22 0 12 2 7 10;b -24 0 12 2 7 10;b 12 0 12 2 6 2;b -14 0 12 2 6 2;b -3 0 26 6 2 6;b 28 0 8 8 3 2;b -36 0 8 8 3 2;b -4 0 0 8 2 4;b -4 0 4 8 1 2;s -34 -34;s 34 34;s -34 34;s 34 -34;s 0 -37;s 0 36"),
    ("Isole (vuoto)", "v;b -8 -1 -8 16 1 16;b -34 -1 -34 12 1 12;b 22 -1 -34 12 1 12;b -34 -1 22 12 1 12;b 22 -1 22 12 1 12;j -24 0 -24 -3 0 -3;j -7 0 -7 -28 0 -28;s -30 -30;j -24 0 24 -3 0 3;j -7 0 7 -28 0 28;s -30 30;j 24 0 -24 3 0 -3;j 7 0 -7 28 0 -28;s 30 -30;j 24 0 24 3 0 3;j 7 0 7 28 0 28;s 30 30"),
    ("Ponte Rotto (vuoto)", "v;b -38 -1 -10 16 1 20;b 22 -1 -10 16 1 20;b -6 -1 -2 12 1 4;b -6 -1 -24 12 1 10;b -6 -1 14 12 1 10;j -24 0 -6 -2 0 -22;j -24 0 6 -2 0 22;j -4 0 -16 -28 0 -4;j -4 0 16 -28 0 4;s -32 -6;s -32 6;s -28 0;j 24 0 -6 2 0 -22;j 24 0 6 2 0 22;j 4 0 -16 28 0 -4;j 4 0 16 28 0 4;s 32 -6;s 32 6;s 28 0"),
    ("Scivolo (surf)", "v;b -48 -14 -30 96 1 60;b -49 -14 -30 1 30 60;b 48 -14 -30 1 30 60;b -48 -14 -31 96 30 1;b -48 -14 30 96 30 1;r -40 0 -20 80 14 8;r -40 0 4 80 14 8;s -34 15 -19;s 34 15 5"),
    ("Distretto (competitiva)", "v;b -54 -1 -54 108 1 108;b -55 0 -54 1 16 108;b 54 0 -54 1 16 108;b -54 0 -55 108 16 1;b -54 0 54 108 16 1;b -42 0 -42 18 4 2;b 24 0 -42 18 4 2;b -42 0 40 18 4 2;b 24 0 40 18 4 2;b -26 0 -28 2 6 18;b 24 0 -28 2 6 18;b -26 0 10 2 6 18;b 24 0 10 2 6 18;b -16 0 -12 10 5 3;b 6 0 9 10 5 3;b -8 0 -34 16 3 2;b -8 0 32 16 3 2;b -40 0 -8 8 3 4;b 32 0 4 8 3 4;b -44 0 -44 12 2 12;b 32 0 32 12 2 12;b -2 0 -2 4 2 4;s -46 0 0;s -46 0 8;s -46 0 -8;s 46 0 0;s 46 0 8;s 46 0 -8"),
    ("Terminale (competitiva)", "v;b -54 -1 -54 108 1 108;b -55 0 -54 1 16 108;b 54 0 -54 1 16 108;b -54 0 -55 108 16 1;b -54 0 54 108 16 1;b -38 0 -38 28 5 3;b 10 0 -38 28 5 3;b -38 0 35 28 5 3;b 10 0 35 28 5 3;b -30 0 -30 3 7 22;b 27 0 -30 3 7 22;b -30 0 8 3 7 22;b 27 0 8 3 7 22;b -12 0 -18 24 4 4;b -12 0 14 24 4 4;b -4 0 -6 8 8 12;b -44 0 -12 10 3 8;b 34 0 4 10 3 8;b -42 0 28 8 3 5;b 34 0 -30 8 3 5;s -46 0 0;s -46 0 10;s -46 0 -10;s 46 0 0;s 46 0 10;s 46 0 -10"),
    ("Casa (CQB)", "v;b -30 -1 -24 60 1 48;b -30 0 -24 1 12 48;b 29 0 -24 1 12 48;b -30 0 -24 60 12 1;b -30 0 23 60 12 1;b -3 0 -18 1 10 12;b -3 0 2 1 10 16;b -28 0 -1 20 9 1;b 8 0 -1 20 9 1;b -18 0 10 8 4 5;b 10 0 -14 7 4 5;b -24 0 7 5 3 4;b 20 0 8 5 3 4;s -24 -18;s 24 18;s -24 18;s 24 -18;s -12 8;s 12 -8"),
    ("Magazzino (CQB)", "v;b -32 -1 -24 64 1 48;b -32 0 -24 1 14 48;b 31 0 -24 1 14 48;b -32 0 -24 64 14 1;b -32 0 23 64 14 1;b -12 0 -18 1 10 14;b -12 0 2 1 10 16;b 10 0 -18 1 10 14;b 10 0 2 1 10 16;b -26 0 -8 8 4 6;b 18 0 -8 8 4 6;b -26 0 10 8 4 6;b 18 0 10 8 4 6;b -4 0 -2 8 3 4;b -4 0 12 8 3 4;s -26 -18;s 26 18;s -26 18;s 26 -18;s 0 -19;s 0 19"),    ("Stazione (CQB)", "v;b -36 -1 -26 72 1 52;b -36 0 -26 72 14 1;b -36 0 25 72 14 1;b -36 0 -26 1 14 52;b 35 0 -26 1 14 52;b -22 0 -17 1 10 15;b -22 0 5 1 10 15;b 21 0 -17 1 10 15;b 21 0 5 1 10 15;b -22 0 -17 16 5 1;b 4 0 -17 17 5 1;b -22 0 19 16 5 1;b 4 0 19 17 5 1;b -5 0 -8 10 4 6;b -5 0 7 10 4 6;b -31 0 -4 7 3 5;b 24 0 -4 7 3 5;b -31 0 12 7 3 5;b 24 0 12 7 3 5;s -30 -21;s -33 0;s -30 21;s 30 -21;s 33 0;s 30 21"),
    ("Uffici (CQB)", "v;b -38 -1 -28 76 1 56;b -38 0 -28 76 13 1;b -38 0 27 76 13 1;b -38 0 -28 1 13 56;b 37 0 -28 1 13 56;b -20 0 -28 1 9 18;b -20 0 0 1 9 28;b 18 0 -28 1 9 18;b 18 0 0 1 9 28;b -20 0 -10 17 7 1;b 4 0 -10 14 7 1;b -20 0 16 17 7 1;b 4 0 16 14 7 1;b -8 0 -22 16 4 4;b -8 0 18 16 4 4;b -32 0 -8 8 3 5;b 24 0 4 8 3 5;b -4 0 1 8 5 5;s -32 -22;s -32 0;s -32 22;s 32 -22;s 32 0;s 32 22"),
    ("Deposito (CQB)", "v;b -40 -1 -30 80 1 60;b -40 0 -30 80 15 1;b -40 0 29 80 15 1;b -40 0 -30 1 15 60;b 39 0 -30 1 15 60;b -25 0 -20 12 5 8;b 13 0 -20 12 5 8;b -25 0 12 12 5 8;b 13 0 12 12 5 8;b -7 0 -24 14 7 4;b -7 0 20 14 7 4;b -34 0 -2 9 4 7;b 25 0 -2 9 4 7;b -14 0 -5 7 3 7;b 7 0 0 7 3 7;b -3 0 -13 6 6 3;b -3 0 10 6 6 3;b -38 0 -14 5 3 5;b 33 0 12 5 3 5;s -34 -24;s -34 -8;s -34 8;s 34 -24;s 34 -8;s 34 8"),
];

/// Valida una mappa ricevuta dalla rete prima di passarla al parser.
/// Rifiuta input enormi, token sconosciuti, numeri non finiti e record malformati.
pub fn validate(text: &str) -> bool {
    if text.is_empty() || text.len() > 15_000 || !text.is_ascii() { return false; }
    let mut count = 0usize;
    for item in text.split(';') {
        if item.trim().is_empty() { continue; }
        count += 1;
        if count > 300 { return false; }
        let mut parts = item.split_whitespace();
        let Some(kind) = parts.next() else { return false; };
        let values: Vec<f32> = match parts.map(|part| part.parse::<f32>()).collect::<Result<Vec<_>, _>>() {
            Ok(v) => v,
            Err(_) => return false,
        };
        if !values.iter().all(|v| v.is_finite() && v.abs() <= 448.0) { return false; }
        let valid_count = match kind {
            "v" => values.is_empty(),
            "b" | "r" | "q" => values.len() == 6 || values.len() == 7,
            "s" => values.len() == 2 || values.len() == 3,
            "j" => values.len() == 6,
            _ => false,
        };
        if !valid_count { return false; }
    }
    count > 0
}

pub fn parse(text: &str) -> (Vec<Brush>, Vec<Vec3>, Vec<(Vec3, Vec3)>) {
    let mut pads = vec![];
    let block = |x: f32, y: f32, z: f32, w: f32, h: f32, d: f32| Brush::block(vec3(x, y, z) * 32.0, vec3(x + w, y + h, z + d) * 32.0);
    let mut map: Vec<Brush> = Vec::new();
    let mut spawns = vec![];
    if text.starts_with("v;") {
        map.clear(); // mappa sospesa: niente pavimento né muri
    }
    for item in text.split(';').take(300) {
        let mut it = item.split_whitespace();
        let kind = it.next();
        let n: Vec<f32> = it.filter_map(|v| v.parse::<f32>().ok()).collect();
        match (kind, n.as_slice()) {
            // Le coordinate hanno un limite, ma larghezza/altezza/profondità
            // sono dimensioni: non vanno troncate allo stesso limite delle coordinate.
            (Some("b"), &[x, y, z, w, h, d]) => map.push(block(
                x.clamp(-224.0, 224.0), y.clamp(-224.0, 224.0), z.clamp(-224.0, 224.0),
                w.clamp(0.0, 448.0), h.clamp(0.0, 448.0), d.clamp(0.0, 448.0))),
            (Some("b"), &[x, y, z, w, h, d, material]) => {
                let mut b = block(x.clamp(-224.0, 224.0), y.clamp(-224.0, 224.0), z.clamp(-224.0, 224.0),
                    w.clamp(0.0, 448.0), h.clamp(0.0, 448.0), d.clamp(0.0, 448.0));
                b.material = material.clamp(0.0, 9.0) as usize;
                map.push(b);
            },
            (Some("r"), &[x, y, z, w, h, d]) | (Some("r"), &[x, y, z, w, h, d, _]) => {
                let b = block(x.clamp(-224.0, 224.0), y.clamp(-224.0, 224.0), z.clamp(-224.0, 224.0),
                    w.clamp(0.0, 448.0), h.clamp(0.0, 448.0), d.clamp(0.0, 448.0));
                let mut ramp = Brush::ramp(b.min, b.max);
                if let Some(material) = n.get(6) { ramp.material = material.clamp(0.0, 9.0) as usize; }
                map.push(ramp);
            }
            (Some("q"), &[x, y, z, w, h, d]) | (Some("q"), &[x, y, z, w, h, d, _]) => {
                let b = block(x.clamp(-224.0, 224.0), y.clamp(-224.0, 224.0), z.clamp(-224.0, 224.0),
                    w.clamp(0.0, 448.0), h.clamp(0.0, 448.0), d.clamp(0.0, 448.0));
                let mut ramp = Brush::ramp_x(b.min, b.max);
                if let Some(material) = n.get(6) { ramp.material = material.clamp(0.0, 9.0) as usize; }
                map.push(ramp);
            }
            (Some("s"), &[x, z]) => spawns.push(vec3(x.clamp(-224.0, 224.0) * 32.0, 1.0, z.clamp(-224.0, 224.0) * 32.0)),
            (Some("s"), &[x, y, z]) => spawns.push(vec3(x.clamp(-224.0, 224.0) * 32.0, y.clamp(-224.0, 224.0) * 32.0 + 1.0, z.clamp(-224.0, 224.0) * 32.0)),
            // booster: x y z del punto di partenza, x y z di arrivo
            (Some("j"), &[x, y, z, tx, ty, tz]) => {
                let (from, to) = (
                    vec3(x.clamp(-224.0, 224.0), y.clamp(-224.0, 224.0), z.clamp(-224.0, 224.0)) * 32.0,
                    vec3(tx.clamp(-224.0, 224.0), ty.clamp(-224.0, 224.0), tz.clamp(-224.0, 224.0)) * 32.0
                );
                let time = (600.0 + (360000.0 - 1600.0 * (to.y - from.y)).max(0.0).sqrt()) / 800.0;
                let flat = (to - from) / time;
                pads.push((from, vec3(flat.x, 600.0, flat.z)));
            }
            _ => {}
        }
    }
    // Nessuno spawn esplicito: il gameplay sceglie i punti standard distribuiti,
    // invece di sovrapporre tutti gli attori al fallback centrale.
    // Le mappe Arena/Sandbox scalano anche gli spawn: pavimento e perimetro
    // devono quindi seguire l'estensione reale della geometria, non restare a 56u.
    if !text.starts_with("v;") {
        let (min_x, max_x, min_z, max_z) = if map.is_empty() {
            (-56.0 * 32.0, 56.0 * 32.0, -56.0 * 32.0, 56.0 * 32.0)
        } else {
            map.iter().fold(
                (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY),
                |(lx, hx, lz, hz), b| (lx.min(b.min.x), hx.max(b.max.x), lz.min(b.min.z), hz.max(b.max.z))
            )
        };
        let margin = 20.0 * 32.0;
        let (x0, z0) = (min_x - margin, min_z - margin);
        let (width, depth) = (max_x - min_x + margin * 2.0, max_z - min_z + margin * 2.0);
        let wall = 32.0;
        map.insert(0, block(x0, -32.0, z0, width, 32.0, depth));
        map.push(block(x0 - wall, 0.0, z0 - wall, wall, 512.0, depth + wall * 2.0));
        map.push(block(x0 + width, 0.0, z0 - wall, wall, 512.0, depth + wall * 2.0));
        map.push(block(x0, 0.0, z0 - wall, width, 512.0, wall));
        map.push(block(x0, 0.0, z0 + depth, width, 512.0, wall));
    }
    (map, spawns, pads)
}

/// Categoria usata nei menu e nei sottomenu di selezione.
pub fn category(name: &str) -> &'static str {
    if name.starts_with("Custom ") { "Personalizzate" }
    else if name.contains("(CQB)") { "CQB" }
    else if name.contains("surf") || name.contains("Surf") { "Surf" }
    else if name.contains("competitiva") { "Competitiva" }
    else if name.contains("vuoto") { "Sandbox" }
    else { "Arena" }
}

/// Slug condiviso con quacher-dev per associare gli override ai nomi mappa.
fn map_slug(name: &str) -> String {
    let mut slug = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() { slug.push(c.to_ascii_lowercase()); }
        else if !slug.ends_with('-') { slug.push('-'); }
    }
    slug.trim_matches('-').to_string()
}

/// Mappe integrate più quelle salvate dall'editor.
fn scale_map_text(text: &str, factor: f32) -> String {
    text.split(';').map(|record| {
        let mut parts = record.split_whitespace();
        let Some(kind) = parts.next() else { return String::new(); };
        let mut values: Vec<String> = parts.map(|value| {
            value.parse::<f32>().map(|n| n.to_string()).unwrap_or_else(|_| value.to_string())
        }).collect();
        let scaled = match kind {
            "b" | "r" | "q" => values.len().min(6),
            "s" | "j" => values.len(),
            _ => 0,
        };
        for value in values.iter_mut().take(scaled) {
            if let Ok(n) = value.parse::<f32>() { *value = (n * factor).to_string(); }
        }
        std::iter::once(kind.to_string()).chain(values).collect::<Vec<_>>().join(" ")
    }).collect::<Vec<_>>().join(";")
}

/// Mappe integrate più quelle salvate dall'editor.
pub fn all() -> Vec<(String, String)> {
    let mut v: Vec<_> = BUILTIN.iter().map(|(n, t)| {
        let name = n.to_string();
        let slug = map_slug(n);
        let override_path = format!("maps/overrides/{slug}.map");
        // Gli override sono già esportati nelle coordinate definitive: non vanno
        // riscalati una seconda volta come le mappe Arena/Sandbox integrate.
        let text = std::fs::read_to_string(&override_path).ok()
            .filter(|text| validate(text))
            .unwrap_or_else(|| {
                let category = category(n);
                if category == "Arena" || category == "Sandbox" { scale_map_text(t, 4.0) } else { t.to_string() }
            });
        (name, text)
    }).collect();
    for i in 1..=4 {
        if let Ok(t) = std::fs::read_to_string(format!("maps/custom{i}.map")) {
            v.push((format!("Custom {i}"), t));
        }
    }
    // Le mappe esportate con nomi nuovi sono disponibili come mappe personalizzate.
    if let Ok(entries) = std::fs::read_dir("maps/overrides") {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("map") { continue; }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else { continue; };
            if BUILTIN.iter().any(|(builtin, _)| map_slug(builtin) == stem) { continue; }
            let name = format!("Custom {}", stem);
            if v.iter().any(|(existing, _)| existing == &name) { continue; }
            if let Ok(text) = std::fs::read_to_string(&path) {
                if validate(&text) { v.push((name, text)); }
            }
        }
    }
    v
}

#[cfg(test)]
mod tests {
    #[test]
    fn slug_override_corrisponde_anche_ai_nomi_con_parentesi() {
        assert_eq!(super::map_slug("Casa (CQB)"), "casa-cqb");
        assert_eq!(super::map_slug("Ponte Rotto (vuoto)"), "ponte-rotto-vuoto");
        assert_eq!(super::map_slug("Distretto (competitiva)"), "distretto-competitiva");
    }

    #[test]
    fn validazione_mappa_rifiuta_input_malformati() {
        assert!(super::validate("v;b -54 0 -54 108 1 108;s 0 0"));
        assert!(!super::validate("b NaN 0 0 1 1 1"));
        assert!(!super::validate("b 0 0 0 1 1"));
        assert!(!super::validate("x 0 0 0"));
        assert!(!super::validate(&"a".repeat(15_001)));
    }

    #[test]
    fn dimensioni_grandi_non_vengono_troncate() {
        let (map, _, _) = super::parse("v;b -54 0 -54 108 1 108");
        assert_eq!(map[0].max.x - map[0].min.x, 108.0 * 32.0);
        assert_eq!(map[0].max.z - map[0].min.z, 108.0 * 32.0);
    }

    #[test]
    fn rampe_x_e_materiali_sono_caricati() {
        let (map, _, _) = super::parse("v;q -4 0 -3 8 4 6 5;b 2 0 2 4 2 4 3");
        assert!(map[0].ramp);
        assert_eq!(map[0].ramp_axis, 1);
        assert_eq!(map[0].material, 5);
        assert_eq!(map[1].material, 3);
    }

    #[test]
    fn il_nono_materiale_dell_editor_viene_conservato() {
        let (map, _, _) = super::parse("v;b 0 0 0 4 2 4 9;r 4 0 0 4 2 4 9;q 8 0 0 4 2 4 9");
        assert_eq!(map.len(), 3);
        assert!(map.iter().all(|brush| brush.material == 9));
    }

    #[test]
    fn mappe_arena_allargate_di_quattro_volte() {
        let (_, source) = super::BUILTIN.iter().find(|(name, _)| *name == "Bastione").unwrap();
        let scaled = super::scale_map_text(source, 4.0);
        let (map, _, _) = super::parse(&scaled);
        let max_x = map.iter().map(|b| b.max.x).fold(f32::NEG_INFINITY, f32::max);
        assert!(max_x > 56.0 * 32.0, "la mappa non ha superato la vecchia estensione: {max_x}");
    }

    #[test]
    fn spawn_mappe_arena_scalate_sopra_il_pavimento() {
        for (name, text) in super::all().iter().filter(|(name, _)| super::category(name) == "Arena" || super::category(name) == "Sandbox") {
            let (map, spawns, _) = super::parse(text);
            assert!(!spawns.is_empty(), "{name}: nessuno spawn");
            for spawn in spawns {
                let from = spawn + macroquad::math::vec3(0.0, 300.0, 0.0);
                let to = spawn - macroquad::math::vec3(0.0, 300.0, 0.0);
                let (fraction, _) = crate::physics::trace(from, to, macroquad::math::vec3(16.0, 0.0, 16.0), &map);
                assert!(fraction < 1.0, "{name}: spawn senza pavimento sotto {spawn}");
                let landed = from.lerp(to, fraction);
                assert!((landed.y - spawn.y).abs() < 80.0, "{name}: pavimento troppo distante dallo spawn {spawn} -> {landed}");
            }
        }
    }

    #[test]
    fn spawn_liberi() {
        for (name, text) in &super::BUILTIN[1..] {
            let (map, spawns, _) = super::parse(text);
            for p in spawns {
                let c = p + macroquad::math::vec3(0.0, 28.0, 0.0);
                let (f, _) = crate::physics::trace(c, c - macroquad::math::Vec3::Y, macroquad::math::vec3(16.0, 28.0, 16.0), &map);
                let inside = map.iter().any(|b| b.planes.iter().all(|(n, d)| n.dot(c) < d + n.abs().dot(macroquad::math::vec3(16.0, 27.0, 16.0))));
                assert!(!inside, "{name}: spawn bloccato {p} {f}");
            }
        }
    }
}

#[cfg(test)]
mod cqb_map_tests {
    use super::*;

    #[test]
    fn le_mappe_cqb_sono_dedicate_e_hanno_spawn_validi() {
        let cqb: Vec<_> = BUILTIN.iter().filter(|(name, _)| category(name) == "CQB").collect();
        assert!(cqb.len() >= 5, "servono almeno cinque mappe CQB dedicate, trovate {}", cqb.len());
        for (name, text) in cqb {
            assert!(validate(text), "mappa CQB non valida: {name}");
            let (_, spawns, _) = parse(text);
            assert!(spawns.len() >= 4, "{name}: servono almeno quattro spawn, trovati {}", spawns.len());
        }
    }
}
