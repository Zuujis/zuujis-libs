//! Made by scripts/sounds.py; do not edit. Where each recorded note is in its file in sounds/: the
//! note it plays (for a drum kit, which drum), how many cents sharp it was measured, and its first sample
//! and length at 44,100 samples a second; `version` is the start of the file's SHA-256. Every recording is CC0 1.0.

#![allow(clippy::approx_constant)] // A measured tuning can happen to read like a constant (-3.14).

use crate::recorded::{Bank, Zone};

/// Versilian Community Sample Library (VCSL), Versilian Studios.
pub const PIANO: Bank = Bank {
    file: "piano.ogg",
    version: "b193a119fc73",
    samples: 7660474,
    held: false,
    zones: &[
        Zone { note: 27, cents: -20.01, start: 0, len: 264600 },
        Zone { note: 30, cents: -8.87, start: 266805, len: 264600 },
        Zone { note: 33, cents: -5.25, start: 533610, len: 264600 },
        Zone { note: 36, cents: -14.30, start: 800415, len: 264600 },
        Zone { note: 39, cents: -9.36, start: 1067220, len: 264600 },
        Zone { note: 42, cents: -3.52, start: 1334025, len: 264600 },
        Zone { note: 45, cents: -6.97, start: 1600830, len: 264600 },
        Zone { note: 48, cents: -5.12, start: 1867635, len: 264600 },
        Zone { note: 50, cents: -5.01, start: 2134440, len: 264600 },
        Zone { note: 52, cents: -4.28, start: 2401245, len: 264600 },
        Zone { note: 54, cents: -1.93, start: 2668050, len: 264600 },
        Zone { note: 56, cents: -4.77, start: 2934855, len: 264600 },
        Zone { note: 58, cents: -8.39, start: 3201660, len: 264600 },
        Zone { note: 60, cents: -3.89, start: 3468465, len: 264600 },
        Zone { note: 62, cents: -8.81, start: 3735270, len: 264600 },
        Zone { note: 64, cents: -7.71, start: 4002075, len: 264600 },
        Zone { note: 66, cents: -7.10, start: 4268880, len: 264600 },
        Zone { note: 68, cents: -1.28, start: 4535685, len: 264600 },
        Zone { note: 70, cents: -5.30, start: 4802490, len: 264600 },
        Zone { note: 72, cents: 0.03, start: 5069295, len: 264600 },
        Zone { note: 74, cents: 0.21, start: 5336100, len: 264600 },
        Zone { note: 76, cents: 0.75, start: 5602905, len: 264600 },
        Zone { note: 78, cents: 2.98, start: 5869710, len: 264600 },
        Zone { note: 80, cents: 2.44, start: 6136515, len: 264600 },
        Zone { note: 82, cents: 3.04, start: 6403320, len: 264600 },
        Zone { note: 83, cents: 2.58, start: 6670125, len: 264600 },
        Zone { note: 84, cents: -0.80, start: 6936930, len: 264600 },
        Zone { note: 87, cents: -4.37, start: 7203735, len: 187729 },
        Zone { note: 90, cents: -0.61, start: 7393669, len: 264600 },
    ],
};

/// Emilyguitar, Karoryfer Samples.
pub const GUITAR: Bank = Bank {
    file: "guitar.ogg",
    version: "1d85ee61fc77",
    samples: 3200301,
    held: false,
    zones: &[
        Zone { note: 40, cents: 4.45, start: 0, len: 186048 },
        Zone { note: 42, cents: 2.64, start: 188253, len: 186048 },
        Zone { note: 45, cents: 6.12, start: 376506, len: 186048 },
        Zone { note: 48, cents: 6.01, start: 564759, len: 186048 },
        Zone { note: 51, cents: 0.02, start: 753012, len: 186048 },
        Zone { note: 54, cents: -4.12, start: 941265, len: 186048 },
        Zone { note: 57, cents: 4.54, start: 1129518, len: 186048 },
        Zone { note: 60, cents: -0.87, start: 1317771, len: 186048 },
        Zone { note: 63, cents: 4.48, start: 1506024, len: 186048 },
        Zone { note: 66, cents: 0.69, start: 1694277, len: 186048 },
        Zone { note: 69, cents: 4.80, start: 1882530, len: 186048 },
        Zone { note: 72, cents: 2.11, start: 2070783, len: 186048 },
        Zone { note: 75, cents: 9.54, start: 2259036, len: 186048 },
        Zone { note: 78, cents: -1.68, start: 2447289, len: 186048 },
        Zone { note: 81, cents: 4.80, start: 2635542, len: 186048 },
        Zone { note: 84, cents: 2.45, start: 2823795, len: 186048 },
        Zone { note: 86, cents: -1.39, start: 3012048, len: 186048 },
    ],
};

/// Growlybass, Karoryfer Samples.
pub const BASS: Bank = Bank {
    file: "bass.ogg",
    version: "002f1e58e93b",
    samples: 2321865,
    held: false,
    zones: &[
        Zone { note: 28, cents: 21.88, start: 0, len: 176400 },
        Zone { note: 30, cents: 1.40, start: 178605, len: 176400 },
        Zone { note: 33, cents: -3.63, start: 357210, len: 176400 },
        Zone { note: 36, cents: -4.14, start: 535815, len: 176400 },
        Zone { note: 39, cents: -0.72, start: 714420, len: 176400 },
        Zone { note: 42, cents: -6.47, start: 893025, len: 176400 },
        Zone { note: 45, cents: -3.55, start: 1071630, len: 176400 },
        Zone { note: 48, cents: 6.40, start: 1250235, len: 176400 },
        Zone { note: 51, cents: 3.37, start: 1428840, len: 176400 },
        Zone { note: 54, cents: -8.22, start: 1607445, len: 176400 },
        Zone { note: 57, cents: 1.37, start: 1786050, len: 176400 },
        Zone { note: 60, cents: 4.55, start: 1964655, len: 176400 },
        Zone { note: 63, cents: 7.00, start: 2143260, len: 176400 },
    ],
};

/// Versilian Studios Chamber Orchestra 2 Community Edition.
pub const STRINGS: Bank = Bank {
    file: "strings.ogg",
    version: "5748f4f58807",
    samples: 4002075,
    held: true,
    zones: &[
        Zone { note: 36, cents: 0.02, start: 0, len: 264600 },
        Zone { note: 40, cents: -6.58, start: 266805, len: 264600 },
        Zone { note: 43, cents: -1.20, start: 533610, len: 264600 },
        Zone { note: 47, cents: 2.57, start: 800415, len: 264600 },
        Zone { note: 50, cents: -0.78, start: 1067220, len: 264600 },
        Zone { note: 55, cents: -6.16, start: 1334025, len: 264600 },
        Zone { note: 59, cents: -0.36, start: 1600830, len: 264600 },
        Zone { note: 62, cents: 2.54, start: 1867635, len: 264600 },
        Zone { note: 66, cents: 1.74, start: 2134440, len: 264600 },
        Zone { note: 69, cents: -0.94, start: 2401245, len: 264600 },
        Zone { note: 72, cents: 0.95, start: 2668050, len: 264600 },
        Zone { note: 76, cents: 2.06, start: 2934855, len: 264600 },
        Zone { note: 79, cents: 0.67, start: 3201660, len: 264600 },
        Zone { note: 83, cents: -6.84, start: 3468465, len: 264600 },
        Zone { note: 86, cents: 1.46, start: 3735270, len: 264600 },
    ],
};

/// Versilian Studios Chamber Orchestra 2 Community Edition.
pub const FLUTE: Bank = Bank {
    file: "flute.ogg",
    version: "0cfea53adf0b",
    samples: 2589520,
    held: true,
    zones: &[
        Zone { note: 60, cents: -4.04, start: 0, len: 264600 },
        Zone { note: 64, cents: -2.13, start: 266805, len: 264600 },
        Zone { note: 69, cents: 1.55, start: 533610, len: 264600 },
        Zone { note: 72, cents: 1.30, start: 800415, len: 264600 },
        Zone { note: 76, cents: -0.07, start: 1067220, len: 264600 },
        Zone { note: 81, cents: -6.10, start: 1334025, len: 264600 },
        Zone { note: 84, cents: -7.37, start: 1600830, len: 264600 },
        Zone { note: 88, cents: 3.56, start: 1867635, len: 264110 },
        Zone { note: 93, cents: 6.14, start: 2133950, len: 242350 },
        Zone { note: 96, cents: 1.56, start: 2378505, len: 208810 },
    ],
};

/// Versilian Community Sample Library (VCSL), Versilian Studios.
pub const MARIMBA: Bank = Bank {
    file: "marimba.ogg",
    version: "3d56cb00aef8",
    samples: 1131231,
    held: false,
    zones: &[
        Zone { note: 41, cents: -2.00, start: 0, len: 132300 },
        Zone { note: 48, cents: 0.98, start: 134505, len: 132300 },
        Zone { note: 55, cents: 0.21, start: 269010, len: 132300 },
        Zone { note: 59, cents: 2.59, start: 403515, len: 132300 },
        Zone { note: 65, cents: -0.28, start: 538020, len: 132300 },
        Zone { note: 72, cents: 4.46, start: 672525, len: 109091 },
        Zone { note: 79, cents: -2.29, start: 783821, len: 96629 },
        Zone { note: 83, cents: 0.11, start: 882655, len: 72231 },
        Zone { note: 89, cents: -2.24, start: 957091, len: 94442 },
        Zone { note: 96, cents: 0.51, start: 1053738, len: 75288 },
    ],
};

/// Versilian Community Sample Library (VCSL), Versilian Studios.
pub const VIBES: Bank = Bank {
    file: "vibes.ogg",
    version: "674b5abf859b",
    samples: 2934855,
    held: false,
    zones: &[
        Zone { note: 53, cents: 1.24, start: 0, len: 264600 },
        Zone { note: 57, cents: 0.04, start: 266805, len: 264600 },
        Zone { note: 60, cents: -0.28, start: 533610, len: 264600 },
        Zone { note: 64, cents: -0.12, start: 800415, len: 264600 },
        Zone { note: 67, cents: -0.15, start: 1067220, len: 264600 },
        Zone { note: 71, cents: -0.05, start: 1334025, len: 264600 },
        Zone { note: 74, cents: -0.02, start: 1600830, len: 264600 },
        Zone { note: 77, cents: -0.02, start: 1867635, len: 264600 },
        Zone { note: 81, cents: -0.01, start: 2134440, len: 264600 },
        Zone { note: 84, cents: -0.05, start: 2401245, len: 264600 },
        Zone { note: 88, cents: -0.01, start: 2668050, len: 264600 },
    ],
};

/// Versilian Community Sample Library (VCSL), Versilian Studios.
pub const CHURCHORGAN: Bank = Bank {
    file: "churchorgan.ogg",
    version: "71dc8bd6448d",
    samples: 5602905,
    held: true,
    zones: &[
        Zone { note: 36, cents: -8.45, start: 0, len: 264600 },
        Zone { note: 39, cents: 2.12, start: 266805, len: 264600 },
        Zone { note: 42, cents: -4.48, start: 533610, len: 264600 },
        Zone { note: 45, cents: 0.26, start: 800415, len: 264600 },
        Zone { note: 48, cents: -0.73, start: 1067220, len: 264600 },
        Zone { note: 51, cents: 1.70, start: 1334025, len: 264600 },
        Zone { note: 54, cents: 4.91, start: 1600830, len: 264600 },
        Zone { note: 57, cents: 3.83, start: 1867635, len: 264600 },
        Zone { note: 60, cents: 2.83, start: 2134440, len: 264600 },
        Zone { note: 63, cents: 0.14, start: 2401245, len: 264600 },
        Zone { note: 66, cents: 0.16, start: 2668050, len: 264600 },
        Zone { note: 69, cents: -3.16, start: 2934855, len: 264600 },
        Zone { note: 72, cents: -3.46, start: 3201660, len: 264600 },
        Zone { note: 75, cents: -3.14, start: 3468465, len: 264600 },
        Zone { note: 78, cents: -0.74, start: 3735270, len: 264600 },
        Zone { note: 81, cents: -0.00, start: 4002075, len: 264600 },
        Zone { note: 84, cents: -3.36, start: 4268880, len: 264600 },
        Zone { note: 87, cents: -8.68, start: 4535685, len: 264600 },
        Zone { note: 90, cents: -3.80, start: 4802490, len: 264600 },
        Zone { note: 93, cents: -1.99, start: 5069295, len: 264600 },
        Zone { note: 96, cents: -1.88, start: 5336100, len: 264600 },
    ],
};

/// Meta Steel Guitar, Meta Open Sound.
pub const ACOUSTIC: Bank = Bank {
    file: "acoustic.ogg",
    version: "9d05f38b1f69",
    samples: 3352203,
    held: false,
    zones: &[
        Zone { note: 40, cents: -0.52, start: 0, len: 220500 },
        Zone { note: 43, cents: 7.76, start: 222705, len: 220500 },
        Zone { note: 46, cents: 4.79, start: 445410, len: 220500 },
        Zone { note: 49, cents: 0.61, start: 668115, len: 220500 },
        Zone { note: 52, cents: -1.63, start: 890820, len: 220500 },
        Zone { note: 55, cents: 8.52, start: 1113525, len: 220500 },
        Zone { note: 58, cents: 5.39, start: 1336230, len: 220500 },
        Zone { note: 61, cents: 7.06, start: 1558935, len: 220500 },
        Zone { note: 64, cents: 3.43, start: 1781640, len: 220500 },
        Zone { note: 67, cents: 5.97, start: 2004345, len: 220500 },
        Zone { note: 70, cents: -1.24, start: 2227050, len: 213530 },
        Zone { note: 73, cents: -0.01, start: 2442785, len: 220500 },
        Zone { note: 76, cents: 4.59, start: 2665490, len: 189766 },
        Zone { note: 79, cents: -2.33, start: 2857461, len: 216346 },
        Zone { note: 82, cents: -2.68, start: 3076012, len: 164891 },
        Zone { note: 84, cents: -6.41, start: 3243108, len: 106890 },
    ],
};

/// Meta Nylon Guitar, Meta Open Sound.
pub const NYLON: Bank = Bank {
    file: "nylon.ogg",
    version: "02a5ece787bb",
    samples: 2444526,
    held: false,
    zones: &[
        Zone { note: 40, cents: -6.47, start: 0, len: 220500 },
        Zone { note: 43, cents: 13.79, start: 222705, len: 220500 },
        Zone { note: 46, cents: 1.92, start: 445410, len: 220500 },
        Zone { note: 49, cents: -3.15, start: 668115, len: 220500 },
        Zone { note: 52, cents: -6.51, start: 890820, len: 220500 },
        Zone { note: 55, cents: 2.02, start: 1113525, len: 220500 },
        Zone { note: 58, cents: -3.45, start: 1336230, len: 185050 },
        Zone { note: 61, cents: -9.90, start: 1523485, len: 164448 },
        Zone { note: 64, cents: -7.10, start: 1690138, len: 220500 },
        Zone { note: 67, cents: -11.19, start: 1912843, len: 172944 },
        Zone { note: 70, cents: -23.56, start: 2087992, len: 91909 },
        Zone { note: 73, cents: -20.90, start: 2182106, len: 103711 },
        Zone { note: 76, cents: -22.72, start: 2288022, len: 72093 },
        Zone { note: 79, cents: -25.59, start: 2362320, len: 80001 },
    ],
};

/// Meta Piano, Meta Open Sound.
pub const FELTPIANO: Bank = Bank {
    file: "feltpiano.ogg",
    version: "ddc80491b55c",
    samples: 5056993,
    held: false,
    zones: &[
        Zone { note: 26, cents: -17.55, start: 0, len: 220500 },
        Zone { note: 29, cents: -16.64, start: 222705, len: 220500 },
        Zone { note: 32, cents: -13.79, start: 445410, len: 220500 },
        Zone { note: 35, cents: -10.42, start: 668115, len: 220500 },
        Zone { note: 38, cents: -7.62, start: 890820, len: 220500 },
        Zone { note: 41, cents: -8.97, start: 1113525, len: 220500 },
        Zone { note: 44, cents: -6.69, start: 1336230, len: 220500 },
        Zone { note: 47, cents: -4.92, start: 1558935, len: 220500 },
        Zone { note: 50, cents: -6.21, start: 1781640, len: 220500 },
        Zone { note: 53, cents: -7.23, start: 2004345, len: 220500 },
        Zone { note: 56, cents: -4.12, start: 2227050, len: 220500 },
        Zone { note: 59, cents: -2.05, start: 2449755, len: 220500 },
        Zone { note: 62, cents: -2.03, start: 2672460, len: 220500 },
        Zone { note: 65, cents: -2.95, start: 2895165, len: 220500 },
        Zone { note: 68, cents: -2.41, start: 3117870, len: 220500 },
        Zone { note: 71, cents: -2.03, start: 3340575, len: 220500 },
        Zone { note: 74, cents: -8.42, start: 3563280, len: 220500 },
        Zone { note: 77, cents: -2.91, start: 3785985, len: 220500 },
        Zone { note: 80, cents: -0.90, start: 4008690, len: 220500 },
        Zone { note: 83, cents: 5.68, start: 4231395, len: 220500 },
        Zone { note: 86, cents: 8.54, start: 4454100, len: 220500 },
        Zone { note: 89, cents: 7.06, start: 4676805, len: 181741 },
        Zone { note: 90, cents: 10.93, start: 4860751, len: 194037 },
    ],
};

/// Versilian Community Sample Library (VCSL), Versilian Studios.
pub const HARPSICHORD: Bank = Bank {
    file: "harpsichord.ogg",
    version: "57be40b852e3",
    samples: 4925500,
    held: false,
    zones: &[
        Zone { note: 34, cents: -7.17, start: 0, len: 176400 },
        Zone { note: 36, cents: -4.67, start: 178605, len: 176400 },
        Zone { note: 38, cents: -2.08, start: 357210, len: 176400 },
        Zone { note: 40, cents: -2.80, start: 535815, len: 176400 },
        Zone { note: 42, cents: -0.59, start: 714420, len: 176400 },
        Zone { note: 44, cents: -6.00, start: 893025, len: 176400 },
        Zone { note: 46, cents: -5.87, start: 1071630, len: 176400 },
        Zone { note: 48, cents: 6.49, start: 1250235, len: 176400 },
        Zone { note: 50, cents: -2.53, start: 1428840, len: 176400 },
        Zone { note: 52, cents: 2.85, start: 1607445, len: 176400 },
        Zone { note: 54, cents: -0.15, start: 1786050, len: 176400 },
        Zone { note: 56, cents: 1.24, start: 1964655, len: 176400 },
        Zone { note: 58, cents: 1.47, start: 2143260, len: 176400 },
        Zone { note: 60, cents: -1.55, start: 2321865, len: 176400 },
        Zone { note: 62, cents: -1.19, start: 2500470, len: 176400 },
        Zone { note: 64, cents: -0.21, start: 2679075, len: 176400 },
        Zone { note: 66, cents: -1.21, start: 2857680, len: 176400 },
        Zone { note: 68, cents: -0.79, start: 3036285, len: 176400 },
        Zone { note: 70, cents: -0.12, start: 3214890, len: 176400 },
        Zone { note: 72, cents: 1.86, start: 3393495, len: 176400 },
        Zone { note: 74, cents: -2.55, start: 3572100, len: 176400 },
        Zone { note: 76, cents: -0.24, start: 3750705, len: 176400 },
        Zone { note: 78, cents: -5.16, start: 3929310, len: 176400 },
        Zone { note: 80, cents: -3.55, start: 4107915, len: 176400 },
        Zone { note: 82, cents: -7.81, start: 4286520, len: 176400 },
        Zone { note: 84, cents: -4.62, start: 4465125, len: 151715 },
        Zone { note: 86, cents: 9.59, start: 4619045, len: 176400 },
        Zone { note: 88, cents: -5.59, start: 4797650, len: 125645 },
    ],
};

/// Versilian Community Sample Library (VCSL), Versilian Studios.
pub const HARP: Bank = Bank {
    file: "harp.ogg",
    version: "9f7171c5f298",
    samples: 3652384,
    held: false,
    zones: &[
        Zone { note: 35, cents: -16.93, start: 0, len: 220500 },
        Zone { note: 38, cents: -5.77, start: 222705, len: 220500 },
        Zone { note: 41, cents: -7.96, start: 445410, len: 220500 },
        Zone { note: 45, cents: -5.19, start: 668115, len: 220500 },
        Zone { note: 52, cents: -5.05, start: 890820, len: 220500 },
        Zone { note: 55, cents: -9.80, start: 1113525, len: 220500 },
        Zone { note: 59, cents: -13.54, start: 1336230, len: 220500 },
        Zone { note: 62, cents: -12.68, start: 1558935, len: 220500 },
        Zone { note: 65, cents: -1.09, start: 1781640, len: 220500 },
        Zone { note: 69, cents: -8.95, start: 2004345, len: 220500 },
        Zone { note: 72, cents: -11.53, start: 2227050, len: 220500 },
        Zone { note: 76, cents: -11.38, start: 2449755, len: 220500 },
        Zone { note: 79, cents: -5.74, start: 2672460, len: 220500 },
        Zone { note: 83, cents: -8.64, start: 2895165, len: 193947 },
        Zone { note: 86, cents: -8.01, start: 3091317, len: 171134 },
        Zone { note: 89, cents: -5.83, start: 3264656, len: 102972 },
        Zone { note: 93, cents: -19.08, start: 3369833, len: 158005 },
        Zone { note: 95, cents: -10.81, start: 3530043, len: 120136 },
    ],
};

/// Versilian Community Sample Library (VCSL), Versilian Studios.
pub const GLOCKENSPIEL: Bank = Bank {
    file: "glockenspiel.ogg",
    version: "2a4f7b5cd0f2",
    samples: 538020,
    held: false,
    zones: &[
        Zone { note: 79, cents: 12.22, start: 0, len: 132300 },
        Zone { note: 91, cents: 12.06, start: 134505, len: 132300 },
        Zone { note: 96, cents: 15.52, start: 269010, len: 132300 },
        Zone { note: 103, cents: 15.78, start: 403515, len: 132300 },
    ],
};

/// Versilian Community Sample Library (VCSL), Versilian Studios.
pub const XYLOPHONE: Bank = Bank {
    file: "xylophone.ogg",
    version: "c8a916c29263",
    samples: 612929,
    held: false,
    zones: &[
        Zone { note: 67, cents: 12.81, start: 0, len: 88200 },
        Zone { note: 72, cents: 12.21, start: 90405, len: 88200 },
        Zone { note: 79, cents: 13.69, start: 180810, len: 88200 },
        Zone { note: 84, cents: 15.38, start: 271215, len: 83215 },
        Zone { note: 91, cents: 16.09, start: 356635, len: 71291 },
        Zone { note: 96, cents: 16.58, start: 430131, len: 64808 },
        Zone { note: 103, cents: 20.55, start: 497144, len: 61100 },
        Zone { note: 108, cents: 15.57, start: 560449, len: 50275 },
    ],
};

/// Versilian Studios Chamber Orchestra 2 Community Edition.
pub const TRUMPET: Bank = Bank {
    file: "trumpet.ogg",
    version: "6e268ac4bb5c",
    samples: 2644191,
    held: true,
    zones: &[
        Zone { note: 53, cents: -3.66, start: 0, len: 245038 },
        Zone { note: 57, cents: -3.67, start: 247243, len: 260303 },
        Zone { note: 60, cents: -1.58, start: 509751, len: 264600 },
        Zone { note: 63, cents: -1.31, start: 776556, len: 264600 },
        Zone { note: 67, cents: 4.95, start: 1043361, len: 264600 },
        Zone { note: 70, cents: 0.35, start: 1310166, len: 264600 },
        Zone { note: 74, cents: 3.17, start: 1576971, len: 264600 },
        Zone { note: 77, cents: -3.74, start: 1843776, len: 264600 },
        Zone { note: 81, cents: 0.07, start: 2110581, len: 264600 },
        Zone { note: 84, cents: -4.81, start: 2377386, len: 264600 },
    ],
};

/// Versilian Studios Chamber Orchestra 2 Community Edition.
pub const TROMBONE: Bank = Bank {
    file: "trombone.ogg",
    version: "bb1306c800cf",
    samples: 2134440,
    held: true,
    zones: &[
        Zone { note: 41, cents: -0.16, start: 0, len: 264600 },
        Zone { note: 46, cents: -0.15, start: 266805, len: 264600 },
        Zone { note: 50, cents: -0.06, start: 533610, len: 264600 },
        Zone { note: 53, cents: -0.01, start: 800415, len: 264600 },
        Zone { note: 60, cents: 0.03, start: 1067220, len: 264600 },
        Zone { note: 61, cents: -0.15, start: 1334025, len: 264600 },
        Zone { note: 63, cents: -0.09, start: 1600830, len: 264600 },
        Zone { note: 65, cents: -0.03, start: 1867635, len: 264600 },
    ],
};

/// Versilian Studios Chamber Orchestra 2 Community Edition.
pub const HORN: Bank = Bank {
    file: "horn.ogg",
    version: "934e8b40474d",
    samples: 2049763,
    held: true,
    zones: &[
        Zone { note: 36, cents: -1.13, start: 0, len: 201928 },
        Zone { note: 39, cents: -1.85, start: 204133, len: 242595 },
        Zone { note: 43, cents: 4.10, start: 448933, len: 264600 },
        Zone { note: 46, cents: 1.44, start: 715738, len: 264600 },
        Zone { note: 50, cents: -4.19, start: 982543, len: 264600 },
        Zone { note: 53, cents: -3.08, start: 1249348, len: 264600 },
        Zone { note: 57, cents: 0.03, start: 1516153, len: 264600 },
        Zone { note: 60, cents: -2.78, start: 1782958, len: 264600 },
    ],
};

/// Versilian Studios Chamber Orchestra 2 Community Edition.
pub const TUBA: Bank = Bank {
    file: "tuba.ogg",
    version: "a20fac37d2ab",
    samples: 1867635,
    held: true,
    zones: &[
        Zone { note: 34, cents: -2.53, start: 0, len: 264600 },
        Zone { note: 39, cents: 0.21, start: 266805, len: 264600 },
        Zone { note: 41, cents: 1.24, start: 533610, len: 264600 },
        Zone { note: 46, cents: -0.54, start: 800415, len: 264600 },
        Zone { note: 50, cents: -5.57, start: 1067220, len: 264600 },
        Zone { note: 53, cents: -5.49, start: 1334025, len: 264600 },
        Zone { note: 58, cents: 6.01, start: 1600830, len: 264600 },
    ],
};

/// Versilian Studios Chamber Orchestra 2 Community Edition.
pub const CLARINET: Bank = Bank {
    file: "clarinet.ogg",
    version: "a2a2fec7fb19",
    samples: 2934855,
    held: true,
    zones: &[
        Zone { note: 50, cents: 3.09, start: 0, len: 264600 },
        Zone { note: 53, cents: 1.16, start: 266805, len: 264600 },
        Zone { note: 58, cents: 0.82, start: 533610, len: 264600 },
        Zone { note: 62, cents: 1.70, start: 800415, len: 264600 },
        Zone { note: 65, cents: 5.03, start: 1067220, len: 264600 },
        Zone { note: 70, cents: 2.25, start: 1334025, len: 264600 },
        Zone { note: 74, cents: 2.40, start: 1600830, len: 264600 },
        Zone { note: 77, cents: 4.11, start: 1867635, len: 264600 },
        Zone { note: 82, cents: 3.04, start: 2134440, len: 264600 },
        Zone { note: 86, cents: 5.71, start: 2401245, len: 264600 },
        Zone { note: 90, cents: -14.16, start: 2668050, len: 264600 },
    ],
};

/// Versilian Studios Chamber Orchestra 2 Community Edition.
pub const OBOE: Bank = Bank {
    file: "oboe.ogg",
    version: "d2034186edb1",
    samples: 2401245,
    held: true,
    zones: &[
        Zone { note: 58, cents: 3.17, start: 0, len: 264600 },
        Zone { note: 62, cents: 2.71, start: 266805, len: 264600 },
        Zone { note: 65, cents: 3.30, start: 533610, len: 264600 },
        Zone { note: 70, cents: 2.28, start: 800415, len: 264600 },
        Zone { note: 74, cents: 2.12, start: 1067220, len: 264600 },
        Zone { note: 77, cents: 3.03, start: 1334025, len: 264600 },
        Zone { note: 82, cents: -1.42, start: 1600830, len: 264600 },
        Zone { note: 86, cents: 0.91, start: 1867635, len: 264600 },
        Zone { note: 89, cents: -0.34, start: 2134440, len: 264600 },
    ],
};

/// Versilian Studios Chamber Orchestra 2 Community Edition.
pub const BASSOON: Bank = Bank {
    file: "bassoon.ogg",
    version: "090fd27c778f",
    samples: 3467185,
    held: true,
    zones: &[
        Zone { note: 34, cents: -0.06, start: 0, len: 264600 },
        Zone { note: 37, cents: -0.11, start: 266805, len: 263320 },
        Zone { note: 41, cents: 0.07, start: 532330, len: 264600 },
        Zone { note: 45, cents: 0.04, start: 799135, len: 264600 },
        Zone { note: 46, cents: 0.50, start: 1065940, len: 264600 },
        Zone { note: 48, cents: -0.03, start: 1332745, len: 264600 },
        Zone { note: 55, cents: 0.60, start: 1599550, len: 264600 },
        Zone { note: 60, cents: 0.22, start: 1866355, len: 264600 },
        Zone { note: 63, cents: 0.90, start: 2133160, len: 264600 },
        Zone { note: 68, cents: 0.01, start: 2399965, len: 264600 },
        Zone { note: 69, cents: -0.36, start: 2666770, len: 264600 },
        Zone { note: 72, cents: 0.42, start: 2933575, len: 264600 },
        Zone { note: 75, cents: 0.26, start: 3200380, len: 264600 },
    ],
};

/// Versilian Community Sample Library (VCSL), Versilian Studios.
pub const SAX: Bank = Bank {
    file: "sax.ogg",
    version: "45ef52b3e0b0",
    samples: 4535685,
    held: true,
    zones: &[
        Zone { note: 44, cents: -0.00, start: 0, len: 264600 },
        Zone { note: 46, cents: -0.25, start: 266805, len: 264600 },
        Zone { note: 48, cents: 0.01, start: 533610, len: 264600 },
        Zone { note: 50, cents: -0.11, start: 800415, len: 264600 },
        Zone { note: 52, cents: 0.03, start: 1067220, len: 264600 },
        Zone { note: 54, cents: -0.17, start: 1334025, len: 264600 },
        Zone { note: 56, cents: -0.23, start: 1600830, len: 264600 },
        Zone { note: 58, cents: 0.01, start: 1867635, len: 264600 },
        Zone { note: 60, cents: 0.23, start: 2134440, len: 264600 },
        Zone { note: 62, cents: -0.01, start: 2401245, len: 264600 },
        Zone { note: 64, cents: -0.14, start: 2668050, len: 264600 },
        Zone { note: 66, cents: 0.04, start: 2934855, len: 264600 },
        Zone { note: 68, cents: 0.04, start: 3201660, len: 264600 },
        Zone { note: 70, cents: 0.14, start: 3468465, len: 264600 },
        Zone { note: 72, cents: -0.17, start: 3735270, len: 264600 },
        Zone { note: 74, cents: 0.12, start: 4002075, len: 264600 },
        Zone { note: 76, cents: -0.02, start: 4268880, len: 264600 },
    ],
};

/// Versilian Studios Chamber Orchestra 2 Community Edition.
pub const VIOLIN: Bank = Bank {
    file: "violin.ogg",
    version: "48aa37b0a2d0",
    samples: 4002075,
    held: true,
    zones: &[
        Zone { note: 55, cents: -3.31, start: 0, len: 264600 },
        Zone { note: 57, cents: -1.31, start: 266805, len: 264600 },
        Zone { note: 60, cents: -8.89, start: 533610, len: 264600 },
        Zone { note: 64, cents: 3.36, start: 800415, len: 264600 },
        Zone { note: 67, cents: 5.40, start: 1067220, len: 264600 },
        Zone { note: 69, cents: 10.05, start: 1334025, len: 264600 },
        Zone { note: 72, cents: -0.86, start: 1600830, len: 264600 },
        Zone { note: 76, cents: 10.73, start: 1867635, len: 264600 },
        Zone { note: 79, cents: 4.24, start: 2134440, len: 264600 },
        Zone { note: 81, cents: -5.88, start: 2401245, len: 264600 },
        Zone { note: 84, cents: -7.93, start: 2668050, len: 264600 },
        Zone { note: 88, cents: 5.89, start: 2934855, len: 264600 },
        Zone { note: 91, cents: -2.65, start: 3201660, len: 264600 },
        Zone { note: 93, cents: 6.74, start: 3468465, len: 264600 },
        Zone { note: 96, cents: 1.27, start: 3735270, len: 264600 },
    ],
};

/// Versilian Studios Chamber Orchestra 2 Community Edition.
pub const UPRIGHTBASS: Bank = Bank {
    file: "uprightbass.ogg",
    version: "514bb25a9bf9",
    samples: 744147,
    held: false,
    zones: &[
        Zone { note: 28, cents: -2.98, start: 0, len: 132300 },
        Zone { note: 30, cents: -5.57, start: 134505, len: 132300 },
        Zone { note: 31, cents: -11.84, start: 269010, len: 132300 },
        Zone { note: 34, cents: 1.08, start: 403515, len: 104307 },
        Zone { note: 36, cents: -12.50, start: 510027, len: 100017 },
        Zone { note: 40, cents: -1.24, start: 612249, len: 129693 },
    ],
};

/// Versilian Studios Chamber Orchestra 2 Community Edition.
pub const CELLO: Bank = Bank {
    file: "cello.ogg",
    version: "0d26eb2dcc24",
    samples: 3468465,
    held: true,
    zones: &[
        Zone { note: 36, cents: 0.02, start: 0, len: 264600 },
        Zone { note: 40, cents: -6.58, start: 266805, len: 264600 },
        Zone { note: 43, cents: -1.20, start: 533610, len: 264600 },
        Zone { note: 47, cents: 2.57, start: 800415, len: 264600 },
        Zone { note: 50, cents: -0.78, start: 1067220, len: 264600 },
        Zone { note: 53, cents: 5.54, start: 1334025, len: 264600 },
        Zone { note: 57, cents: -1.84, start: 1600830, len: 264600 },
        Zone { note: 60, cents: 1.05, start: 1867635, len: 264600 },
        Zone { note: 64, cents: -13.41, start: 2134440, len: 264600 },
        Zone { note: 67, cents: 0.77, start: 2401245, len: 264600 },
        Zone { note: 71, cents: 4.02, start: 2668050, len: 264600 },
        Zone { note: 74, cents: -0.11, start: 2934855, len: 264600 },
        Zone { note: 77, cents: 3.65, start: 3201660, len: 264600 },
    ],
};

/// Versilian Studios Chamber Orchestra 2 Community Edition.
pub const VIOLA: Bank = Bank {
    file: "viola.ogg",
    version: "d8000330a0aa",
    samples: 3468465,
    held: true,
    zones: &[
        Zone { note: 48, cents: 0.81, start: 0, len: 264600 },
        Zone { note: 50, cents: -1.83, start: 266805, len: 264600 },
        Zone { note: 52, cents: 1.51, start: 533610, len: 264600 },
        Zone { note: 55, cents: -6.16, start: 800415, len: 264600 },
        Zone { note: 59, cents: -0.36, start: 1067220, len: 264600 },
        Zone { note: 62, cents: -2.92, start: 1334025, len: 264600 },
        Zone { note: 65, cents: -2.79, start: 1600830, len: 264600 },
        Zone { note: 69, cents: 5.26, start: 1867635, len: 264600 },
        Zone { note: 72, cents: -1.79, start: 2134440, len: 264600 },
        Zone { note: 76, cents: 7.86, start: 2401245, len: 264600 },
        Zone { note: 79, cents: 2.54, start: 2668050, len: 264600 },
        Zone { note: 83, cents: -7.62, start: 2934855, len: 264600 },
        Zone { note: 86, cents: -0.93, start: 3201660, len: 264600 },
    ],
};

/// Versilian Studios Chamber Orchestra 2 Community Edition.
pub const DOUBLEBASS: Bank = Bank {
    file: "doublebass.ogg",
    version: "47cb0973d033",
    samples: 3735270,
    held: true,
    zones: &[
        Zone { note: 28, cents: -0.26, start: 0, len: 264600 },
        Zone { note: 30, cents: 1.08, start: 266805, len: 264600 },
        Zone { note: 31, cents: 0.48, start: 533610, len: 264600 },
        Zone { note: 34, cents: 0.27, start: 800415, len: 264600 },
        Zone { note: 36, cents: -0.64, start: 1067220, len: 264600 },
        Zone { note: 38, cents: -0.39, start: 1334025, len: 264600 },
        Zone { note: 40, cents: -0.51, start: 1600830, len: 264600 },
        Zone { note: 42, cents: -1.12, start: 1867635, len: 264600 },
        Zone { note: 44, cents: -0.16, start: 2134440, len: 264600 },
        Zone { note: 45, cents: -2.30, start: 2401245, len: 264600 },
        Zone { note: 49, cents: -1.01, start: 2668050, len: 264600 },
        Zone { note: 52, cents: 0.17, start: 2934855, len: 264600 },
        Zone { note: 56, cents: -1.73, start: 3201660, len: 264600 },
        Zone { note: 59, cents: -1.73, start: 3468465, len: 264600 },
    ],
};

/// Versilian Studios Chamber Orchestra 2 Community Edition.
pub const PICCOLO: Bank = Bank {
    file: "piccolo.ogg",
    version: "be278575f5da",
    samples: 1334025,
    held: true,
    zones: &[
        Zone { note: 79, cents: 3.21, start: 0, len: 264600 },
        Zone { note: 84, cents: -7.88, start: 266805, len: 264600 },
        Zone { note: 91, cents: 4.91, start: 533610, len: 264600 },
        Zone { note: 96, cents: 7.69, start: 800415, len: 264600 },
        Zone { note: 103, cents: -3.63, start: 1067220, len: 264600 },
    ],
};

/// Versilian Community Sample Library (VCSL), Versilian Studios.
pub const TIMPANI: Bank = Bank {
    file: "timpani.ogg",
    version: "87ee121e058e",
    samples: 931740,
    held: false,
    zones: &[
        Zone { note: 40, cents: 30.11, start: 0, len: 176400 },
        Zone { note: 43, cents: 27.23, start: 178605, len: 176400 },
        Zone { note: 46, cents: 17.67, start: 357210, len: 176400 },
        Zone { note: 50, cents: 4.36, start: 535815, len: 176400 },
        Zone { note: 53, cents: 6.52, start: 714420, len: 88256 },
        Zone { note: 57, cents: 7.78, start: 804881, len: 124654 },
    ],
};

/// Gogodze Phu Vol II, Karoryfer Samples; clap from VCSL, Versilian Studios.
pub const DRUMS: Bank = Bank {
    file: "drums.ogg",
    version: "cc35f841060e",
    samples: 211266,
    held: false,
    zones: &[
        Zone { note: 0, cents: 0.00, start: 0, len: 64095 },
        Zone { note: 1, cents: 0.00, start: 66300, len: 66150 },
        Zone { note: 2, cents: 0.00, start: 134655, len: 39601 },
        Zone { note: 3, cents: 0.00, start: 176461, len: 32600 },
    ],
};

/// MuseScore Drumline (MDL), S. Christian Collins and Amir Oosman.
pub const MARCHING_SNARE: Bank = Bank {
    file: "marching_snare.ogg",
    version: "5b74f8763580",
    samples: 362889,
    held: false,
    zones: &[
        Zone { note: 57, cents: 0.00, start: 0, len: 20054 },
        Zone { note: 58, cents: 0.00, start: 22259, len: 29151 },
        Zone { note: 59, cents: 0.00, start: 53615, len: 30227 },
        Zone { note: 60, cents: 0.00, start: 53615, len: 30227 },
        Zone { note: 61, cents: 0.00, start: 86047, len: 28955 },
        Zone { note: 62, cents: 0.00, start: 117207, len: 21374 },
        Zone { note: 63, cents: 0.00, start: 140786, len: 15524 },
        Zone { note: 64, cents: 0.00, start: 158515, len: 25140 },
        Zone { note: 65, cents: 0.00, start: 185860, len: 22206 },
        Zone { note: 66, cents: 0.00, start: 210271, len: 25434 },
        Zone { note: 67, cents: 0.00, start: 237910, len: 20738 },
        Zone { note: 68, cents: 0.00, start: 260853, len: 20151 },
        Zone { note: 72, cents: 0.00, start: 283209, len: 15621 },
        Zone { note: 73, cents: 0.00, start: 301035, len: 16795 },
        Zone { note: 74, cents: 0.00, start: 320035, len: 21227 },
        Zone { note: 76, cents: 0.00, start: 343467, len: 17217 },
    ],
};

/// MuseScore Drumline (MDL), S. Christian Collins and Amir Oosman.
pub const MARCHING_BASS: Bank = Bank {
    file: "marching_bass.ogg",
    version: "93971967bc95",
    samples: 2263399,
    held: false,
    zones: &[
        Zone { note: 36, cents: 0.00, start: 0, len: 88200 },
        Zone { note: 37, cents: 0.00, start: 90405, len: 88200 },
        Zone { note: 38, cents: 0.00, start: 180810, len: 75322 },
        Zone { note: 39, cents: 0.00, start: 180810, len: 75322 },
        Zone { note: 40, cents: 0.00, start: 258337, len: 38871 },
        Zone { note: 41, cents: 0.00, start: 258337, len: 38871 },
        Zone { note: 42, cents: 0.00, start: 299413, len: 37847 },
        Zone { note: 43, cents: 0.00, start: 299413, len: 37847 },
        Zone { note: 44, cents: 0.00, start: 339465, len: 33208 },
        Zone { note: 45, cents: 0.00, start: 339465, len: 33208 },
        Zone { note: 46, cents: 0.00, start: 374878, len: 31479 },
        Zone { note: 48, cents: 0.00, start: 408562, len: 57805 },
        Zone { note: 49, cents: 0.00, start: 468572, len: 75351 },
        Zone { note: 50, cents: 0.00, start: 546128, len: 59807 },
        Zone { note: 51, cents: 0.00, start: 608140, len: 48608 },
        Zone { note: 52, cents: 0.00, start: 658953, len: 33653 },
        Zone { note: 53, cents: 0.00, start: 694811, len: 40904 },
        Zone { note: 54, cents: 0.00, start: 737920, len: 33769 },
        Zone { note: 55, cents: 0.00, start: 773894, len: 32401 },
        Zone { note: 56, cents: 0.00, start: 808500, len: 26685 },
        Zone { note: 57, cents: 0.00, start: 837390, len: 31698 },
        Zone { note: 58, cents: 0.00, start: 871293, len: 31579 },
        Zone { note: 60, cents: 0.00, start: 0, len: 88200 },
        Zone { note: 61, cents: 0.00, start: 90405, len: 88200 },
        Zone { note: 62, cents: 0.00, start: 180810, len: 75322 },
        Zone { note: 63, cents: 0.00, start: 905077, len: 60577 },
        Zone { note: 64, cents: 0.00, start: 258337, len: 38871 },
        Zone { note: 65, cents: 0.00, start: 967859, len: 34630 },
        Zone { note: 66, cents: 0.00, start: 299413, len: 37847 },
        Zone { note: 67, cents: 0.00, start: 1004694, len: 35462 },
        Zone { note: 68, cents: 0.00, start: 339465, len: 33208 },
        Zone { note: 69, cents: 0.00, start: 1042361, len: 26500 },
        Zone { note: 70, cents: 0.00, start: 374878, len: 31479 },
        Zone { note: 72, cents: 0.00, start: 1071066, len: 45092 },
        Zone { note: 73, cents: 0.00, start: 1118363, len: 58798 },
        Zone { note: 74, cents: 0.00, start: 1179366, len: 46669 },
        Zone { note: 75, cents: 0.00, start: 1228240, len: 37771 },
        Zone { note: 76, cents: 0.00, start: 1268216, len: 19174 },
        Zone { note: 77, cents: 0.00, start: 1289595, len: 15864 },
        Zone { note: 78, cents: 0.00, start: 1307664, len: 20065 },
        Zone { note: 79, cents: 0.00, start: 1329934, len: 17821 },
        Zone { note: 80, cents: 0.00, start: 1349960, len: 16137 },
        Zone { note: 81, cents: 0.00, start: 1368302, len: 14452 },
        Zone { note: 82, cents: 0.00, start: 1384959, len: 17774 },
        Zone { note: 84, cents: 0.00, start: 1404938, len: 56594 },
        Zone { note: 85, cents: 0.00, start: 1463737, len: 69518 },
        Zone { note: 86, cents: 0.00, start: 1535460, len: 55177 },
        Zone { note: 87, cents: 0.00, start: 1592842, len: 47451 },
        Zone { note: 88, cents: 0.00, start: 1642498, len: 32349 },
        Zone { note: 89, cents: 0.00, start: 1677052, len: 35094 },
        Zone { note: 90, cents: 0.00, start: 1714351, len: 24796 },
        Zone { note: 91, cents: 0.00, start: 1741352, len: 21583 },
        Zone { note: 92, cents: 0.00, start: 1765140, len: 17602 },
        Zone { note: 93, cents: 0.00, start: 1784947, len: 16755 },
        Zone { note: 94, cents: 0.00, start: 1803907, len: 17801 },
        Zone { note: 95, cents: 0.00, start: 1823913, len: 16339 },
        Zone { note: 96, cents: 0.00, start: 1842457, len: 44088 },
        Zone { note: 97, cents: 0.00, start: 1888750, len: 55489 },
        Zone { note: 98, cents: 0.00, start: 1946444, len: 44042 },
        Zone { note: 99, cents: 0.00, start: 1992691, len: 27986 },
        Zone { note: 100, cents: 0.00, start: 2022882, len: 44088 },
        Zone { note: 101, cents: 0.00, start: 2069175, len: 33816 },
        Zone { note: 102, cents: 0.00, start: 2105196, len: 36053 },
        Zone { note: 103, cents: 0.00, start: 2143454, len: 29186 },
        Zone { note: 104, cents: 0.00, start: 2174845, len: 30582 },
        Zone { note: 105, cents: 0.00, start: 2207632, len: 28226 },
        Zone { note: 106, cents: 0.00, start: 2238063, len: 23131 },
    ],
};

/// MuseScore Drumline (MDL), S. Christian Collins and Amir Oosman.
pub const MARCHING_TENORS: Bank = Bank {
    file: "marching_tenors.ogg",
    version: "78ba24b12113",
    samples: 2494209,
    held: false,
    zones: &[
        Zone { note: 45, cents: 0.00, start: 0, len: 23699 },
        Zone { note: 47, cents: 0.00, start: 25904, len: 45484 },
        Zone { note: 48, cents: 0.00, start: 73593, len: 66150 },
        Zone { note: 49, cents: 0.00, start: 141948, len: 55373 },
        Zone { note: 50, cents: 0.00, start: 199526, len: 43739 },
        Zone { note: 51, cents: 0.00, start: 245470, len: 40673 },
        Zone { note: 52, cents: 0.00, start: 288348, len: 29827 },
        Zone { note: 53, cents: 0.00, start: 320380, len: 26328 },
        Zone { note: 54, cents: 0.00, start: 348913, len: 66150 },
        Zone { note: 55, cents: 0.00, start: 417268, len: 66150 },
        Zone { note: 56, cents: 0.00, start: 485623, len: 50968 },
        Zone { note: 57, cents: 0.00, start: 538796, len: 34987 },
        Zone { note: 58, cents: 0.00, start: 575988, len: 40061 },
        Zone { note: 59, cents: 0.00, start: 618254, len: 36912 },
        Zone { note: 60, cents: 0.00, start: 657371, len: 66150 },
        Zone { note: 61, cents: 0.00, start: 725726, len: 62835 },
        Zone { note: 62, cents: 0.00, start: 790766, len: 50783 },
        Zone { note: 63, cents: 0.00, start: 843754, len: 31051 },
        Zone { note: 64, cents: 0.00, start: 877010, len: 27028 },
        Zone { note: 65, cents: 0.00, start: 906243, len: 32888 },
        Zone { note: 66, cents: 0.00, start: 657371, len: 66150 },
        Zone { note: 67, cents: 0.00, start: 725726, len: 62835 },
        Zone { note: 68, cents: 0.00, start: 790766, len: 50783 },
        Zone { note: 69, cents: 0.00, start: 843754, len: 31051 },
        Zone { note: 70, cents: 0.00, start: 877010, len: 27028 },
        Zone { note: 71, cents: 0.00, start: 906243, len: 32888 },
        Zone { note: 72, cents: 0.00, start: 941336, len: 66150 },
        Zone { note: 73, cents: 0.00, start: 1009691, len: 63228 },
        Zone { note: 74, cents: 0.00, start: 1075124, len: 40774 },
        Zone { note: 75, cents: 0.00, start: 1118103, len: 39011 },
        Zone { note: 76, cents: 0.00, start: 1159319, len: 35337 },
        Zone { note: 77, cents: 0.00, start: 1196861, len: 35512 },
        Zone { note: 78, cents: 0.00, start: 1234578, len: 44935 },
        Zone { note: 79, cents: 0.00, start: 1281718, len: 39860 },
        Zone { note: 80, cents: 0.00, start: 1323783, len: 32805 },
        Zone { note: 81, cents: 0.00, start: 1358793, len: 32188 },
        Zone { note: 82, cents: 0.00, start: 1393186, len: 29389 },
        Zone { note: 83, cents: 0.00, start: 1424780, len: 24316 },
        Zone { note: 84, cents: 0.00, start: 1451301, len: 60954 },
        Zone { note: 85, cents: 0.00, start: 1514460, len: 50169 },
        Zone { note: 86, cents: 0.00, start: 1566834, len: 41145 },
        Zone { note: 87, cents: 0.00, start: 1610184, len: 26590 },
        Zone { note: 88, cents: 0.00, start: 1638979, len: 26241 },
        Zone { note: 89, cents: 0.00, start: 1667425, len: 22917 },
        Zone { note: 90, cents: 0.00, start: 1692547, len: 52841 },
        Zone { note: 91, cents: 0.00, start: 1747593, len: 46439 },
        Zone { note: 92, cents: 0.00, start: 1796237, len: 35585 },
        Zone { note: 93, cents: 0.00, start: 1834027, len: 26940 },
        Zone { note: 94, cents: 0.00, start: 1863172, len: 22567 },
        Zone { note: 95, cents: 0.00, start: 1887944, len: 20511 },
        Zone { note: 96, cents: 0.00, start: 1910660, len: 59706 },
        Zone { note: 97, cents: 0.00, start: 1972571, len: 51446 },
        Zone { note: 98, cents: 0.00, start: 2026222, len: 40403 },
        Zone { note: 99, cents: 0.00, start: 2068830, len: 33063 },
        Zone { note: 100, cents: 0.00, start: 2104098, len: 30264 },
        Zone { note: 101, cents: 0.00, start: 2136567, len: 40151 },
        Zone { note: 102, cents: 0.00, start: 2178923, len: 66150 },
        Zone { note: 103, cents: 0.00, start: 2247278, len: 61460 },
        Zone { note: 104, cents: 0.00, start: 2310943, len: 66150 },
        Zone { note: 105, cents: 0.00, start: 2379298, len: 42335 },
        Zone { note: 106, cents: 0.00, start: 2423838, len: 40061 },
        Zone { note: 107, cents: 0.00, start: 2466104, len: 25900 },
    ],
};
