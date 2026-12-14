//! Pure-Rust WebM (VP8 keyframe + EBML/Matroska) video encoder.
//!
//! Encodes pixel-art animation frames as sharp intra-only VP8 frames (`loop_filter_level = 0`)
//! inside a standard `.webm` container so exports work identically on desktop and WebAssembly
//! with zero external runtime binaries or extra crate dependencies.

use crate::model::project::Project;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum WebmQuality {
    #[default]
    High,
    Medium,
    Small,
}

impl WebmQuality {
    pub fn qindex(self) -> u8 {
        match self {
            WebmQuality::High => 4,
            WebmQuality::Medium => 16,
            WebmQuality::Small => 36,
        }
    }
}

// ============================================================================
// RFC 6386 VP8 Tables
// ============================================================================

const DCT_0: usize = 0;
const DCT_1: usize = 1;
const DCT_2: usize = 2;
const DCT_3: usize = 3;
const DCT_4: usize = 4;
const DCT_CAT1: usize = 5;
const DCT_CAT2: usize = 6;
const DCT_CAT3: usize = 7;
const DCT_CAT4: usize = 8;
const DCT_CAT5: usize = 9;
const DCT_CAT6: usize = 10;
const DCT_EOB: usize = 11;

const KF_YMODE_PROBS: [u8; 4] = [145, 156, 163, 128];
const KF_UV_MODE_PROBS: [u8; 3] = [142, 114, 183];

const ZIGZAG: [usize; 16] = [0, 1, 4, 8, 5, 2, 3, 6, 9, 12, 13, 10, 7, 11, 14, 15];
const COEFF_BANDS: [usize; 16] = [0, 1, 2, 3, 6, 4, 5, 6, 6, 6, 6, 6, 6, 6, 6, 7];
const DCT_CAT_BASE: [i32; 6] = [5, 7, 11, 19, 35, 67];

const PROB_DCT_CAT: [[u8; 12]; 6] = [
    [159, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [165, 145, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [173, 148, 140, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [176, 155, 140, 135, 0, 0, 0, 0, 0, 0, 0, 0],
    [180, 157, 141, 134, 130, 0, 0, 0, 0, 0, 0, 0],
    [254, 254, 243, 230, 196, 177, 153, 140, 133, 130, 129, 0],
];

#[rustfmt::skip]
const DC_QUANT: [i16; 128] = [
      4,   5,   6,   7,   8,   9,  10,  10,
     11,  12,  13,  14,  15,  16,  17,  17,
     18,  19,  20,  20,  21,  21,  22,  22,
     23,  23,  24,  25,  25,  26,  27,  28,
     29,  30,  31,  32,  33,  34,  35,  36,
     37,  37,  38,  39,  40,  41,  42,  43,
     44,  45,  46,  46,  47,  48,  49,  50,
     51,  52,  53,  54,  55,  56,  57,  58,
     59,  60,  61,  62,  63,  64,  65,  66,
     67,  68,  69,  70,  71,  72,  73,  74,
     75,  76,  76,  77,  78,  79,  80,  81,
     82,  83,  84,  85,  86,  87,  88,  89,
     91,  93,  95,  96,  98, 100, 101, 102,
    104, 106, 108, 110, 112, 114, 116, 118,
    122, 124, 126, 128, 130, 132, 134, 136,
    138, 140, 143, 145, 148, 151, 154, 157,
];

#[rustfmt::skip]
const AC_QUANT: [i16; 128] = [
      4,   5,   6,   7,   8,    9,  10,  11,
     12,  13,  14,  15,  16,  17,  18,  19,
     20,  21,  22,  23,  24,  25,  26,  27,
     28,  29,  30,  31,  32,  33,  34,  35,
     36,  37,  38,  39,  40,  41,  42,  43,
     44,  45,  46,  47,  48,  49,  50,  51,
     52,  53,  54,  55,  56,  57,  58,  60,
     62,  64,  66,  68,  70,  72,  74,  76,
     78,  80,  82,  84,  86,  88,  90,  92,
     94,  96,  98, 100, 102, 104, 106, 108,
    110, 112, 114, 116, 119, 122, 125, 128,
    131, 134, 137, 140, 143, 146, 149, 152,
    155, 158, 161, 164, 167, 170, 173, 177,
    181, 185, 189, 193, 197, 201, 205, 209,
    213, 217, 221, 225, 229, 234, 239, 245,
    249, 254, 259, 264, 269, 274, 279, 284,
];

#[rustfmt::skip]
const COEFF_UPDATE_PROBS: [[[[u8; 11]; 3]; 8]; 4] = [
    [
        [[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[176, 246, 255, 255, 255, 255, 255, 255, 255, 255, 255], [223, 241, 252, 255, 255, 255, 255, 255, 255, 255, 255], [249, 253, 253, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 244, 252, 255, 255, 255, 255, 255, 255, 255, 255], [234, 254, 254, 255, 255, 255, 255, 255, 255, 255, 255], [253, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 246, 254, 255, 255, 255, 255, 255, 255, 255, 255], [239, 253, 254, 255, 255, 255, 255, 255, 255, 255, 255], [254, 255, 254, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 248, 254, 255, 255, 255, 255, 255, 255, 255, 255], [251, 255, 254, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 253, 254, 255, 255, 255, 255, 255, 255, 255, 255], [251, 254, 254, 255, 255, 255, 255, 255, 255, 255, 255], [254, 255, 254, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 254, 253, 255, 254, 255, 255, 255, 255, 255, 255], [250, 255, 254, 255, 254, 255, 255, 255, 255, 255, 255], [254, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
    ],
    [
        [[217, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [225, 252, 241, 253, 255, 255, 254, 255, 255, 255, 255], [234, 250, 241, 250, 253, 255, 253, 254, 255, 255, 255]],
        [[255, 254, 255, 255, 255, 255, 255, 255, 255, 255, 255], [223, 254, 254, 255, 255, 255, 255, 255, 255, 255, 255], [238, 253, 254, 254, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 248, 254, 255, 255, 255, 255, 255, 255, 255, 255], [249, 254, 255, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 253, 255, 255, 255, 255, 255, 255, 255, 255, 255], [247, 254, 255, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 253, 254, 255, 255, 255, 255, 255, 255, 255, 255], [252, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 254, 254, 255, 255, 255, 255, 255, 255, 255, 255], [253, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 254, 253, 255, 255, 255, 255, 255, 255, 255, 255], [250, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [254, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
    ],
    [
        [[186, 251, 250, 255, 255, 255, 255, 255, 255, 255, 255], [234, 251, 244, 254, 255, 255, 255, 255, 255, 255, 255], [251, 251, 243, 253, 254, 255, 254, 255, 255, 255, 255]],
        [[255, 253, 254, 255, 255, 255, 255, 255, 255, 255, 255], [236, 253, 254, 255, 255, 255, 255, 255, 255, 255, 255], [251, 253, 253, 254, 254, 255, 255, 255, 255, 255, 255]],
        [[255, 254, 254, 255, 255, 255, 255, 255, 255, 255, 255], [254, 254, 254, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 254, 255, 255, 255, 255, 255, 255, 255, 255, 255], [254, 254, 255, 255, 255, 255, 255, 255, 255, 255, 255], [254, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [254, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
    ],
    [
        [[248, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [250, 254, 252, 254, 255, 255, 255, 255, 255, 255, 255], [248, 254, 249, 253, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 253, 253, 255, 255, 255, 255, 255, 255, 255, 255], [246, 253, 253, 255, 255, 255, 255, 255, 255, 255, 255], [252, 254, 251, 254, 254, 255, 255, 255, 255, 255, 255]],
        [[255, 254, 252, 255, 255, 255, 255, 255, 255, 255, 255], [248, 254, 253, 255, 255, 255, 255, 255, 255, 255, 255], [253, 255, 254, 254, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 251, 254, 255, 255, 255, 255, 255, 255, 255, 255], [245, 251, 254, 255, 255, 255, 255, 255, 255, 255, 255], [253, 253, 254, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 251, 253, 255, 255, 255, 255, 255, 255, 255, 255], [252, 253, 254, 255, 255, 255, 255, 255, 255, 255, 255], [255, 254, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 252, 255, 255, 255, 255, 255, 255, 255, 255, 255], [249, 255, 254, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 254, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 255, 253, 255, 255, 255, 255, 255, 255, 255, 255], [250, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
        [[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [254, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255], [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]],
    ],
];

#[rustfmt::skip]
const DEFAULT_COEFF_PROBS: [[[[u8; 11]; 3]; 8]; 4] = [
    [
        [[128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128], [128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128], [128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128]],
        [[253, 136, 254, 255, 228, 219, 128, 128, 128, 128, 128], [189, 129, 242, 255, 227, 213, 255, 219, 128, 128, 128], [106, 126, 227, 252, 214, 209, 255, 255, 128, 128, 128]],
        [[1, 98, 248, 255, 236, 226, 255, 255, 128, 128, 128], [181, 133, 238, 254, 221, 234, 255, 154, 128, 128, 128], [78, 134, 202, 247, 198, 180, 255, 219, 128, 128, 128]],
        [[1, 185, 249, 255, 243, 255, 128, 128, 128, 128, 128], [184, 150, 247, 255, 236, 224, 128, 128, 128, 128, 128], [77, 110, 216, 255, 236, 230, 128, 128, 128, 128, 128]],
        [[1, 101, 251, 255, 241, 255, 128, 128, 128, 128, 128], [170, 139, 241, 252, 236, 209, 255, 255, 128, 128, 128], [37, 116, 196, 243, 228, 255, 255, 255, 128, 128, 128]],
        [[1, 204, 254, 255, 245, 255, 128, 128, 128, 128, 128], [207, 160, 250, 255, 238, 128, 128, 128, 128, 128, 128], [102, 103, 231, 255, 211, 171, 128, 128, 128, 128, 128]],
        [[1, 152, 252, 255, 240, 255, 128, 128, 128, 128, 128], [177, 135, 243, 255, 234, 225, 128, 128, 128, 128, 128], [80, 129, 211, 255, 194, 224, 128, 128, 128, 128, 128]],
        [[1, 1, 255, 128, 128, 128, 128, 128, 128, 128, 128], [246, 1, 255, 128, 128, 128, 128, 128, 128, 128, 128], [255, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128]],
    ],
    [
        [[198, 35, 237, 223, 193, 187, 162, 160, 145, 155, 62], [131, 45, 198, 221, 172, 176, 220, 157, 252, 221, 1], [68, 47, 146, 208, 149, 167, 221, 162, 255, 223, 128]],
        [[1, 149, 241, 255, 221, 224, 255, 255, 128, 128, 128], [184, 141, 234, 253, 222, 220, 255, 199, 128, 128, 128], [81, 99, 181, 242, 176, 190, 249, 202, 255, 255, 128]],
        [[1, 129, 232, 253, 214, 197, 242, 196, 255, 255, 128], [99, 121, 210, 250, 201, 198, 255, 202, 128, 128, 128], [23, 91, 163, 242, 170, 187, 247, 210, 255, 255, 128]],
        [[1, 200, 246, 255, 234, 255, 128, 128, 128, 128, 128], [109, 178, 241, 255, 231, 245, 255, 255, 128, 128, 128], [44, 130, 201, 253, 205, 192, 255, 255, 128, 128, 128]],
        [[1, 132, 239, 251, 219, 209, 255, 165, 128, 128, 128], [94, 136, 225, 251, 218, 190, 255, 255, 128, 128, 128], [22, 100, 174, 245, 186, 161, 255, 199, 128, 128, 128]],
        [[1, 182, 249, 255, 232, 235, 128, 128, 128, 128, 128], [124, 143, 241, 255, 227, 234, 128, 128, 128, 128, 128], [35, 77, 181, 251, 193, 211, 255, 205, 128, 128, 128]],
        [[1, 157, 247, 255, 236, 231, 255, 255, 128, 128, 128], [121, 141, 235, 255, 225, 227, 255, 255, 128, 128, 128], [45, 99, 188, 251, 195, 217, 255, 224, 128, 128, 128]],
        [[1, 1, 251, 255, 213, 255, 128, 128, 128, 128, 128], [203, 1, 248, 255, 255, 128, 128, 128, 128, 128, 128], [137, 1, 177, 255, 224, 255, 128, 128, 128, 128, 128]],
    ],
    [
        [[253, 9, 248, 251, 207, 208, 255, 192, 128, 128, 128], [175, 13, 224, 243, 193, 185, 249, 198, 255, 255, 128], [73, 17, 171, 221, 161, 179, 236, 167, 255, 234, 128]],
        [[1, 95, 247, 253, 212, 183, 255, 255, 128, 128, 128], [239, 90, 244, 250, 211, 209, 255, 255, 128, 128, 128], [155, 77, 195, 248, 188, 195, 255, 255, 128, 128, 128]],
        [[1, 24, 239, 251, 218, 219, 255, 205, 128, 128, 128], [201, 51, 219, 255, 196, 186, 128, 128, 128, 128, 128], [69, 46, 190, 239, 201, 218, 255, 228, 128, 128, 128]],
        [[1, 191, 251, 255, 255, 128, 128, 128, 128, 128, 128], [223, 165, 249, 255, 213, 255, 128, 128, 128, 128, 128], [141, 124, 248, 255, 255, 128, 128, 128, 128, 128, 128]],
        [[1, 16, 248, 255, 255, 128, 128, 128, 128, 128, 128], [190, 36, 230, 255, 236, 255, 128, 128, 128, 128, 128], [149, 1, 255, 128, 128, 128, 128, 128, 128, 128, 128]],
        [[1, 226, 255, 128, 128, 128, 128, 128, 128, 128, 128], [247, 192, 255, 128, 128, 128, 128, 128, 128, 128, 128], [240, 128, 255, 128, 128, 128, 128, 128, 128, 128, 128]],
        [[1, 134, 252, 255, 255, 128, 128, 128, 128, 128, 128], [213, 62, 250, 255, 255, 128, 128, 128, 128, 128, 128], [55, 93, 255, 128, 128, 128, 128, 128, 128, 128, 128]],
        [[128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128], [128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128], [128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128]],
    ],
    [
        [[202, 24, 213, 235, 186, 191, 220, 160, 240, 175, 255], [126, 38, 182, 232, 169, 184, 228, 174, 255, 187, 128], [61, 46, 138, 219, 151, 178, 240, 170, 255, 216, 128]],
        [[1, 112, 230, 250, 199, 191, 247, 159, 255, 255, 128], [166, 109, 228, 252, 211, 215, 255, 174, 128, 128, 128], [39, 77, 162, 232, 172, 180, 245, 178, 255, 255, 128]],
        [[1, 52, 220, 246, 198, 199, 249, 220, 255, 255, 128], [124, 74, 191, 243, 183, 193, 250, 221, 255, 255, 128], [24, 71, 130, 219, 154, 170, 243, 182, 255, 255, 128]],
        [[1, 182, 225, 249, 219, 240, 255, 224, 128, 128, 128], [149, 150, 226, 252, 216, 205, 255, 171, 128, 128, 128], [28, 108, 170, 242, 183, 194, 254, 223, 255, 255, 128]],
        [[1, 81, 230, 252, 204, 203, 255, 192, 128, 128, 128], [123, 102, 209, 247, 188, 196, 255, 233, 128, 128, 128], [20, 95, 153, 243, 164, 173, 255, 203, 128, 128, 128]],
        [[1, 222, 248, 255, 216, 213, 128, 128, 128, 128, 128], [168, 175, 246, 252, 235, 205, 255, 255, 128, 128, 128], [47, 116, 215, 255, 211, 212, 255, 255, 128, 128, 128]],
        [[1, 121, 236, 253, 212, 214, 255, 255, 128, 128, 128], [141, 84, 213, 252, 201, 202, 255, 219, 128, 128, 128], [42, 80, 160, 240, 162, 185, 255, 205, 128, 128, 128]],
        [[1, 1, 255, 128, 128, 128, 128, 128, 128, 128, 128], [244, 1, 255, 128, 128, 128, 128, 128, 128, 128, 128], [238, 1, 255, 128, 128, 128, 128, 128, 128, 128, 128]],
    ],
];

// ============================================================================
// RFC 6386 Boolean Arithmetic Encoder
// ============================================================================

struct BoolEncoder {
    lowvalue: u32,
    range: u32,
    count: i32,
    buf: Vec<u8>,
}

impl BoolEncoder {
    fn new() -> Self {
        Self {
            lowvalue: 0,
            range: 255,
            count: -24,
            buf: Vec::with_capacity(1024),
        }
    }

    #[inline]
    fn encode_bool(&mut self, prob: u8, bit: bool) {
        let split = 1 + (((self.range - 1) * u32::from(prob)) >> 8);
        if bit {
            self.lowvalue += split;
            self.range -= split;
        } else {
            self.range = split;
        }
        while self.range < 128 {
            self.range <<= 1;
            if (self.lowvalue & (1 << 31)) != 0 {
                if let Some(pos) = self.buf.iter().rposition(|&b| b != 255) {
                    self.buf[pos] += 1;
                    for b in &mut self.buf[pos + 1..] {
                        *b = 0;
                    }
                }
            }
            self.lowvalue <<= 1;
            self.count += 1;
            if self.count == 0 {
                self.buf.push((self.lowvalue >> 24) as u8);
                self.lowvalue &= (1 << 24) - 1;
                self.count = -8;
            }
        }
    }

    #[inline]
    fn encode_flag(&mut self, bit: bool) {
        self.encode_bool(128, bit);
    }

    #[inline]
    fn encode_literal(&mut self, bits: u8, value: u32) {
        for shift in (0..bits).rev() {
            self.encode_flag(((value >> shift) & 1) != 0);
        }
    }

    fn finish(mut self) -> Vec<u8> {
        for _ in 0..48 {
            self.encode_flag(false);
        }
        self.buf
    }
}

// ============================================================================
// 4x4 Transforms & Closed-Loop Quantization
// ============================================================================

fn fdct4x4(input: &[i32; 16]) -> [i32; 16] {
    // 2D orthonormal DCT-II scaled by 2.0 so DC = sum(input)/2, matching transform::idct4x4
    const C: [[f64; 4]; 4] = [
        [0.5, 0.5, 0.5, 0.5],
        [
            0.6532814824381883,
            0.2705980500730985,
            -0.2705980500730985,
            -0.6532814824381883,
        ],
        [0.5, -0.5, -0.5, 0.5],
        [
            0.2705980500730985,
            -0.6532814824381883,
            0.6532814824381883,
            -0.2705980500730985,
        ],
    ];
    let mut tmp = [0.0f64; 16];
    for r in 0..4 {
        for c in 0..4 {
            let mut s = 0.0;
            for k in 0..4 {
                s += f64::from(input[r * 4 + k]) * C[c][k];
            }
            tmp[r * 4 + c] = s;
        }
    }
    let mut out = [0i32; 16];
    for r in 0..4 {
        for c in 0..4 {
            let mut s = 0.0;
            for k in 0..4 {
                s += C[r][k] * tmp[k * 4 + c];
            }
            out[r * 4 + c] = (s * 2.0).round() as i32;
        }
    }
    out
}

fn idct4x4(block: &mut [i32; 16]) {
    const CONST1: i64 = 20091;
    const CONST2: i64 = 35468;
    for i in 0..4 {
        let b0 = i64::from(block[i]);
        let b1 = i64::from(block[4 + i]);
        let b2 = i64::from(block[8 + i]);
        let b3 = i64::from(block[12 + i]);
        let a1 = b0 + b2;
        let d_b1 = b0 - b2;
        let c1 = ((b1 * CONST2) >> 16) - (b3 + ((b3 * CONST1) >> 16));
        let d1 = (b1 + ((b1 * CONST1) >> 16)) + ((b3 * CONST2) >> 16);
        block[i] = (a1 + d1) as i32;
        block[4 + i] = (d_b1 + c1) as i32;
        block[12 + i] = (a1 - d1) as i32;
        block[8 + i] = (d_b1 - c1) as i32;
    }
    for i in 0..4 {
        let b0 = i64::from(block[4 * i]);
        let b1 = i64::from(block[4 * i + 1]);
        let b2 = i64::from(block[4 * i + 2]);
        let b3 = i64::from(block[4 * i + 3]);
        let a1 = b0 + b2;
        let d_b1 = b0 - b2;
        let c1 = ((b1 * CONST2) >> 16) - (b3 + ((b3 * CONST1) >> 16));
        let d1 = (b1 + ((b1 * CONST1) >> 16)) + ((b3 * CONST2) >> 16);
        block[4 * i] = ((a1 + d1 + 4) >> 3) as i32;
        block[4 * i + 3] = ((a1 - d1 + 4) >> 3) as i32;
        block[4 * i + 1] = ((d_b1 + c1 + 4) >> 3) as i32;
        block[4 * i + 2] = ((d_b1 - c1 + 4) >> 3) as i32;
    }
}

fn fwht4x4(input: &[i32; 16]) -> [i32; 16] {
    let mut tmp = [0i32; 16];
    for r in 0..4 {
        let i0 = input[r * 4];
        let i1 = input[r * 4 + 1];
        let i2 = input[r * 4 + 2];
        let i3 = input[r * 4 + 3];
        let a = i0 + i3;
        let b = i1 + i2;
        let c = i1 - i2;
        let d = i0 - i3;
        tmp[r * 4] = a + b;
        tmp[r * 4 + 1] = c + d;
        tmp[r * 4 + 2] = a - b;
        tmp[r * 4 + 3] = d - c;
    }
    let mut out = [0i32; 16];
    for col in 0..4 {
        let i0 = tmp[col];
        let i1 = tmp[4 + col];
        let i2 = tmp[8 + col];
        let i3 = tmp[12 + col];
        let a = i0 + i3;
        let b = i1 + i2;
        let c = i1 - i2;
        let d = i0 - i3;
        let s0 = a + b;
        let s1 = c + d;
        let s2 = a - b;
        let s3 = d - c;
        out[col] = (s0 + if s0 < 0 { 1 } else { 0 }) / 2;
        out[4 + col] = (s1 + if s1 < 0 { 1 } else { 0 }) / 2;
        out[8 + col] = (s2 + if s2 < 0 { 1 } else { 0 }) / 2;
        out[12 + col] = (s3 + if s3 < 0 { 1 } else { 0 }) / 2;
    }
    // Scale to match iwht4x4's `(v + 3) >> 3` gain (16x input -> 2x output)
    for v in &mut out {
        *v = (*v + if *v >= 0 { 8 } else { -8 }) / 16;
    }
    out
}

fn iwht4x4(block: &mut [i32; 16]) {
    for i in 0..4 {
        let a1 = block[i] + block[12 + i];
        let b1 = block[4 + i] + block[8 + i];
        let c1 = block[4 + i] - block[8 + i];
        let d1 = block[i] - block[12 + i];
        block[i] = a1 + b1;
        block[4 + i] = c1 + d1;
        block[8 + i] = a1 - b1;
        block[12 + i] = d1 - c1;
    }
    for r in 0..4 {
        let base = r * 4;
        let a1 = block[base] + block[base + 3];
        let b1 = block[base + 1] + block[base + 2];
        let c1 = block[base + 1] - block[base + 2];
        let d1 = block[base] - block[base + 3];
        block[base] = (a1 + b1 + 3) >> 3;
        block[base + 1] = (c1 + d1 + 3) >> 3;
        block[base + 2] = (a1 - b1 + 3) >> 3;
        block[base + 3] = (d1 - c1 + 3) >> 3;
    }
}

#[inline]
fn quantize_val(coeff: i32, q: i16) -> i32 {
    let q = i32::from(q.max(1));
    if coeff >= 0 {
        (coeff + q / 2) / q
    } else {
        -((-coeff + q / 2) / q)
    }
}

// ============================================================================
// Token Entropy Encoding
// ============================================================================

fn encode_coeff_token(enc: &mut BoolEncoder, probs: &[u8; 11], token: usize, skip_eob: bool) {
    // Matches DCT_TOKEN_TREE in RFC 6386
    // Node 0: EOB vs rest
    if !skip_eob {
        if token == DCT_EOB {
            enc.encode_bool(probs[0], false);
            return;
        }
        enc.encode_bool(probs[0], true);
    }
    // Node 1: DCT_0 vs non-zero
    if token == DCT_0 {
        enc.encode_bool(probs[1], false);
        return;
    }
    enc.encode_bool(probs[1], true);

    // Node 2: DCT_1 vs >1
    if token == DCT_1 {
        enc.encode_bool(probs[2], false);
        return;
    }
    enc.encode_bool(probs[2], true);

    // Node 3: {2, 3, 4} vs CAT1..6
    if token <= DCT_4 {
        enc.encode_bool(probs[3], false);
        // Node 4: DCT_2 vs {3, 4}
        if token == DCT_2 {
            enc.encode_bool(probs[4], false);
            return;
        }
        enc.encode_bool(probs[4], true);
        // Node 5: DCT_3 vs DCT_4
        enc.encode_bool(probs[5], token == DCT_4);
    } else {
        enc.encode_bool(probs[3], true);
        // Node 6: {CAT1, CAT2} vs {CAT3..6}
        if token <= DCT_CAT2 {
            enc.encode_bool(probs[6], false);
            // Node 7: CAT1 vs CAT2
            enc.encode_bool(probs[7], token == DCT_CAT2);
        } else {
            enc.encode_bool(probs[6], true);
            // Node 8: {CAT3, CAT4} vs {CAT5, CAT6}
            if token <= DCT_CAT4 {
                enc.encode_bool(probs[8], false);
                // Node 9: CAT3 vs CAT4
                enc.encode_bool(probs[9], token == DCT_CAT4);
            } else {
                enc.encode_bool(probs[8], true);
                // Node 10: CAT5 vs CAT6
                enc.encode_bool(probs[10], token == DCT_CAT6);
            }
        }
    }
}

fn encode_block_coeffs(
    enc: &mut BoolEncoder,
    qcoeffs: &[i32; 16],
    plane: usize,
    initial_complexity: usize,
) -> bool {
    let first = if plane == 0 { 1 } else { 0 };
    let last_nz = (first..16).rfind(|&i| qcoeffs[ZIGZAG[i]] != 0);
    let Some(last_nz) = last_nz else {
        encode_coeff_token(
            enc,
            &DEFAULT_COEFF_PROBS[plane][COEFF_BANDS[first]][initial_complexity.min(2)],
            DCT_EOB,
            false,
        );
        return false;
    };

    let mut complexity = initial_complexity.min(2);
    let mut skip = false;

    for i in first..=last_nz {
        let v = qcoeffs[ZIGZAG[i]];
        let abs_v = v.abs();
        let probs = &DEFAULT_COEFF_PROBS[plane][COEFF_BANDS[i]][complexity];
        if abs_v == 0 {
            encode_coeff_token(enc, probs, DCT_0, skip);
            skip = true;
            complexity = 0;
            continue;
        }

        let token = match abs_v {
            1 => DCT_1,
            2 => DCT_2,
            3 => DCT_3,
            4 => DCT_4,
            5..=6 => DCT_CAT1,
            7..=10 => DCT_CAT2,
            11..=18 => DCT_CAT3,
            19..=34 => DCT_CAT4,
            35..=66 => DCT_CAT5,
            _ => DCT_CAT6,
        };
        encode_coeff_token(enc, probs, token, skip);

        if token >= DCT_CAT1 {
            let cat = token - DCT_CAT1;
            let extra = abs_v - DCT_CAT_BASE[cat];
            let cat_probs = &PROB_DCT_CAT[cat];
            let num_bits = cat_probs.iter().take_while(|&&p| p != 0).count();
            for (bit_idx, &prob) in cat_probs.iter().enumerate().take(num_bits) {
                let shift = num_bits - 1 - bit_idx;
                enc.encode_bool(prob, ((extra >> shift) & 1) != 0);
            }
        }

        enc.encode_flag(v < 0);
        skip = false;
        complexity = if abs_v == 1 { 1 } else { 2 };
    }

    if last_nz < 15 {
        let probs = &DEFAULT_COEFF_PROBS[plane][COEFF_BANDS[last_nz + 1]][complexity];
        encode_coeff_token(enc, probs, DCT_EOB, false);
    }
    true
}

// ============================================================================
// RGB -> YUV420 & VP8 Keyframe Encoder
// ============================================================================

#[inline]
fn rgb_to_yuv_bt601(r: u8, g: u8, b: u8) -> (u8, u8, u8) {
    let rf = i32::from(r);
    let gf = i32::from(g);
    let bf = i32::from(b);
    let y = ((66 * rf + 129 * gf + 25 * bf + 128) >> 8) + 16;
    let u = ((-38 * rf - 74 * gf + 112 * bf + 128) >> 8) + 128;
    let v = ((112 * rf - 94 * gf - 18 * bf + 128) >> 8) + 128;
    (
        y.clamp(16, 235) as u8,
        u.clamp(16, 240) as u8,
        v.clamp(16, 240) as u8,
    )
}

fn rgba_to_padded_yuv420(
    width: u32,
    height: u32,
    rgba: &[u8],
    bg_rgb: [u8; 3],
) -> (Vec<u8>, Vec<u8>, Vec<u8>, usize, usize) {
    let mbw = (width as usize).div_ceil(16);
    let mbh = (height as usize).div_ceil(16);
    let pw = mbw * 16;
    let ph = mbh * 16;
    let cw = mbw * 8;
    let ch = mbh * 8;

    let mut y_buf = vec![0u8; pw * ph];
    let mut u_full = vec![0u8; pw * ph];
    let mut v_full = vec![0u8; pw * ph];

    for py in 0..ph {
        let sy = py.min(height as usize - 1);
        for px in 0..pw {
            let sx = px.min(width as usize - 1);
            let idx = (sy * width as usize + sx) * 4;
            let r = rgba[idx];
            let g = rgba[idx + 1];
            let b = rgba[idx + 2];
            let a = rgba[idx + 3];
            let (cr, cg, cb) = if a == 255 {
                (r, g, b)
            } else if a == 0 {
                (bg_rgb[0], bg_rgb[1], bg_rgb[2])
            } else {
                let af = u32::from(a);
                let inv = 255 - af;
                (
                    ((u32::from(r) * af + u32::from(bg_rgb[0]) * inv + 127) / 255) as u8,
                    ((u32::from(g) * af + u32::from(bg_rgb[1]) * inv + 127) / 255) as u8,
                    ((u32::from(b) * af + u32::from(bg_rgb[2]) * inv + 127) / 255) as u8,
                )
            };
            let (y, u, v) = rgb_to_yuv_bt601(cr, cg, cb);
            let dst = py * pw + px;
            y_buf[dst] = y;
            u_full[dst] = u;
            v_full[dst] = v;
        }
    }

    let mut u_buf = vec![0u8; cw * ch];
    let mut v_buf = vec![0u8; cw * ch];
    for cy in 0..ch {
        let y0 = cy * 2;
        for cx in 0..cw {
            let x0 = cx * 2;
            let i00 = y0 * pw + x0;
            let i01 = i00 + 1;
            let i10 = (y0 + 1) * pw + x0;
            let i11 = i10 + 1;
            u_buf[cy * cw + cx] = ((u16::from(u_full[i00])
                + u16::from(u_full[i01])
                + u16::from(u_full[i10])
                + u16::from(u_full[i11])
                + 2)
                / 4) as u8;
            v_buf[cy * cw + cx] = ((u16::from(v_full[i00])
                + u16::from(v_full[i01])
                + u16::from(v_full[i10])
                + u16::from(v_full[i11])
                + 2)
                / 4) as u8;
        }
    }

    (y_buf, u_buf, v_buf, mbw, mbh)
}

#[inline]
fn dc_predict_value(top: &[u8], left: &[u8], has_top: bool, has_left: bool, shift: u32) -> u8 {
    let mut sum = 0u32;
    let mut shf = shift;
    if has_left {
        for &v in left {
            sum += u32::from(v);
        }
        shf += 1;
    }
    if has_top {
        for &v in top {
            sum += u32::from(v);
        }
        shf += 1;
    }
    if !has_left && !has_top {
        128
    } else {
        ((sum + (1 << (shf - 1))) >> shf) as u8
    }
}

pub fn encode_vp8_keyframe(
    width: u32,
    height: u32,
    rgba: &[u8],
    bg_rgb: [u8; 3],
    qindex: u8,
) -> Result<Vec<u8>, String> {
    if width == 0 || height == 0 || width > 16383 || height > 16383 {
        return Err("Invalid VP8 frame dimensions".to_string());
    }
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| "VP8 frame buffer size overflow".to_string())?;
    if rgba.len() < expected {
        return Err("RGBA buffer too small for VP8 keyframe".to_string());
    }

    let qidx = qindex.min(127) as usize;
    let ydc = DC_QUANT[qidx];
    let yac = AC_QUANT[qidx];
    let y2dc = DC_QUANT[qidx] * 2;
    let y2ac = ((i32::from(AC_QUANT[qidx]) * 155) / 100).max(8) as i16;
    let uvdc = DC_QUANT[qidx].min(132);
    let uvac = AC_QUANT[qidx];

    let (y_buf, u_buf, v_buf, mbw, mbh) = rgba_to_padded_yuv420(width, height, rgba, bg_rgb);
    let pw = mbw * 16;
    let cw = mbw * 8;

    let mut header_enc = BoolEncoder::new();
    // Keyframe color_space = 0, pixel_type = 0
    header_enc.encode_literal(1, 0);
    header_enc.encode_literal(1, 0);
    // segments_enabled = 0
    header_enc.encode_flag(false);
    // filter_type = 0, filter_level = 0 (disable loop filter for sharp pixel art), sharpness = 0
    header_enc.encode_flag(false);
    header_enc.encode_literal(6, 0);
    header_enc.encode_literal(3, 0);
    // loop_filter_adjustments_enabled = 0
    header_enc.encode_flag(false);
    // num_partitions = 1 (encoded as log2 = 0)
    header_enc.encode_literal(2, 0);

    // Quantization indices: yac_abs = qidx, all deltas = 0
    header_enc.encode_literal(7, qidx as u32);
    for _ in 0..5 {
        header_enc.encode_flag(false);
    }

    // refresh_entropy_probs = 0
    header_enc.encode_literal(1, 0);

    // Token probability updates: all false (use RFC 6386 default tables)
    for plane in &COEFF_UPDATE_PROBS {
        for band in plane {
            for ctx_row in band {
                for &prob in ctx_row {
                    header_enc.encode_bool(prob, false);
                }
            }
        }
    }

    // mb_no_skip_coeff = 0
    header_enc.encode_literal(1, 0);

    let mut token_enc = BoolEncoder::new();

    let mut top_border_y = vec![127u8; pw];
    let mut top_border_u = vec![127u8; cw];
    let mut top_border_v = vec![127u8; cw];

    // Complexity: [y2, y0, y1, y2, y3, u0, u1, v0, v1]
    let mut top_complexity = vec![[0u8; 9]; mbw];

    for mby in 0..mbh {
        let mut left_border_y = [129u8; 16];
        let mut left_border_u = [129u8; 8];
        let mut left_border_v = [129u8; 8];
        let mut left_complexity = [0u8; 9];

        for mbx in 0..mbw {
            // Macroblock header: luma_mode = DC_PRED, chroma_mode = DC_PRED
            // KEYFRAME_YMODE_TREE = [-B_PRED, 2, 4, 6, -DC_PRED, -V_PRED, -H_PRED, -TM_PRED]
            header_enc.encode_bool(KF_YMODE_PROBS[0], true);
            header_enc.encode_bool(KF_YMODE_PROBS[1], false);
            header_enc.encode_bool(KF_YMODE_PROBS[2], false);
            // KEYFRAME_UV_MODE_TREE = [-DC_PRED, 2, -V_PRED, 4, -H_PRED, -TM_PRED]
            header_enc.encode_bool(KF_UV_MODE_PROBS[0], false);

            // --- Luma 16x16 DC_PRED ---
            let y_pred = dc_predict_value(
                &top_border_y[mbx * 16..mbx * 16 + 16],
                &left_border_y,
                mby > 0,
                mbx > 0,
                3,
            );
            let mut y_dct_q = [[0i32; 16]; 16];
            let mut y2_in = [0i32; 16];

            for sy in 0..4 {
                for sx in 0..4 {
                    let b = sy * 4 + sx;
                    let mut res = [0i32; 16];
                    for py in 0..4 {
                        let row_y = mby * 16 + sy * 4 + py;
                        for px in 0..4 {
                            let col_x = mbx * 16 + sx * 4 + px;
                            res[py * 4 + px] =
                                i32::from(y_buf[row_y * pw + col_x]) - i32::from(y_pred);
                        }
                    }
                    let dct = fdct4x4(&res);
                    y2_in[b] = dct[0];
                    for k in 1..16 {
                        y_dct_q[b][k] = quantize_val(dct[k], yac);
                    }
                }
            }

            // Y2 WHT & encode
            let y2_wht = fwht4x4(&y2_in);
            let mut y2_q = [0i32; 16];
            y2_q[0] = quantize_val(y2_wht[0], y2dc);
            for k in 1..16 {
                y2_q[k] = quantize_val(y2_wht[k], y2ac);
            }
            let y2_nz = encode_block_coeffs(
                &mut token_enc,
                &y2_q,
                1,
                usize::from(top_complexity[mbx][0] + left_complexity[0]),
            );
            let y2_flag = u8::from(y2_nz);
            top_complexity[mbx][0] = y2_flag;
            left_complexity[0] = y2_flag;

            // Dequantize Y2 + IWHT for exact border reconstruction
            let mut y2_dq = [0i32; 16];
            y2_dq[0] = y2_q[0] * i32::from(y2dc);
            for k in 1..16 {
                y2_dq[k] = y2_q[k] * i32::from(y2ac);
            }
            iwht4x4(&mut y2_dq);

            // Encode 16 Y blocks (plane = 0) & reconstruct bottom/right borders
            let mut y_recon = [0u8; 256];
            for sy in 0..4 {
                let mut left_c = left_complexity[sy + 1];
                for sx in 0..4 {
                    let b = sy * 4 + sx;
                    let nz = encode_block_coeffs(
                        &mut token_enc,
                        &y_dct_q[b],
                        0,
                        usize::from(top_complexity[mbx][sx + 1] + left_c),
                    );
                    let flag = u8::from(nz);
                    top_complexity[mbx][sx + 1] = flag;
                    left_c = flag;

                    let mut dq = [0i32; 16];
                    dq[0] = y2_dq[b];
                    for k in 1..16 {
                        dq[k] = y_dct_q[b][k] * i32::from(yac);
                    }
                    idct4x4(&mut dq);
                    for py in 0..4 {
                        for px in 0..4 {
                            let val = (i32::from(y_pred) + dq[py * 4 + px]).clamp(0, 255) as u8;
                            y_recon[(sy * 4 + py) * 16 + sx * 4 + px] = val;
                        }
                    }
                }
                left_complexity[sy + 1] = left_c;
            }
            // Unused warning guard if needed (`ydc` is only for B_PRED, DC comes from Y2)
            let _ = ydc;
            for i in 0..16 {
                top_border_y[mbx * 16 + i] = y_recon[15 * 16 + i];
                left_border_y[i] = y_recon[i * 16 + 15];
            }

            // --- Chroma U & V 8x8 DC_PRED ---
            for (plane_idx, (cbuf, top_b, left_b, c_off)) in [
                (&u_buf, &mut top_border_u, &mut left_border_u, 5usize),
                (&v_buf, &mut top_border_v, &mut left_border_v, 7usize),
            ]
            .into_iter()
            .enumerate()
            {
                let _ = plane_idx;
                let uv_pred = dc_predict_value(
                    &top_b[mbx * 8..mbx * 8 + 8],
                    left_b,
                    mby > 0,
                    mbx > 0,
                    2,
                );
                let mut uv_recon = [0u8; 64];
                for sy in 0..2 {
                    let mut left_c = left_complexity[c_off + sy];
                    for sx in 0..2 {
                        let mut res = [0i32; 16];
                        for py in 0..4 {
                            let row_y = mby * 8 + sy * 4 + py;
                            for px in 0..4 {
                                let col_x = mbx * 8 + sx * 4 + px;
                                res[py * 4 + px] =
                                    i32::from(cbuf[row_y * cw + col_x]) - i32::from(uv_pred);
                            }
                        }
                        let dct = fdct4x4(&res);
                        let mut q = [0i32; 16];
                        q[0] = quantize_val(dct[0], uvdc);
                        for k in 1..16 {
                            q[k] = quantize_val(dct[k], uvac);
                        }
                        let nz = encode_block_coeffs(
                            &mut token_enc,
                            &q,
                            2,
                            usize::from(top_complexity[mbx][c_off + sx] + left_c),
                        );
                        let flag = u8::from(nz);
                        top_complexity[mbx][c_off + sx] = flag;
                        left_c = flag;

                        let mut dq = [0i32; 16];
                        dq[0] = q[0] * i32::from(uvdc);
                        for k in 1..16 {
                            dq[k] = q[k] * i32::from(uvac);
                        }
                        idct4x4(&mut dq);
                        for py in 0..4 {
                            for px in 0..4 {
                                let val =
                                    (i32::from(uv_pred) + dq[py * 4 + px]).clamp(0, 255) as u8;
                                uv_recon[(sy * 4 + py) * 8 + sx * 4 + px] = val;
                            }
                        }
                    }
                    left_complexity[c_off + sy] = left_c;
                }
                for i in 0..8 {
                    top_b[mbx * 8 + i] = uv_recon[7 * 8 + i];
                    left_b[i] = uv_recon[i * 8 + 7];
                }
            }
        }
    }

    let part0 = header_enc.finish();
    let part1 = token_enc.finish();

    let part0_len = u32::try_from(part0.len())
        .map_err(|_| "VP8 first partition overflow".to_string())?;
    let frame_tag = (1u32 << 4) | (part0_len << 5); // keyframe=0, version=0, show_frame=1

    let mut out = Vec::with_capacity(10 + part0.len() + part1.len());
    out.extend_from_slice(&frame_tag.to_le_bytes()[..3]);
    out.extend_from_slice(&[0x9d, 0x01, 0x2a]);
    out.extend_from_slice(&(width as u16).to_le_bytes());
    out.extend_from_slice(&(height as u16).to_le_bytes());
    out.extend_from_slice(&part0);
    out.extend_from_slice(&part1);
    Ok(out)
}

// ============================================================================
// EBML / WebM Muxer
// ============================================================================

fn write_ebml_vint_size(out: &mut Vec<u8>, size: usize) {
    // 8-byte fixed VINT size (0x01_00_00_00_00_00_00_00 | size) works cleanly for all containers
    let v = 0x0100_0000_0000_0000u64 | (size as u64);
    out.extend_from_slice(&v.to_be_bytes());
}

fn write_ebml_uint_var(val: u64) -> Vec<u8> {
    if val == 0 {
        return vec![0];
    }
    let bytes = val.to_be_bytes();
    let first = bytes.iter().position(|&b| b != 0).unwrap_or(7);
    bytes[first..].to_vec()
}

fn write_element(out: &mut Vec<u8>, id: &[u8], payload: &[u8]) {
    out.extend_from_slice(id);
    write_ebml_vint_size(out, payload.len());
    out.extend_from_slice(payload);
}

fn write_uint_element(out: &mut Vec<u8>, id: &[u8], val: u64) {
    let data = write_ebml_uint_var(val);
    write_element(out, id, &data);
}

fn encode_simple_block_header(track_num: u8, rel_tc: i16, keyframe: bool) -> [u8; 4] {
    let flags = if keyframe { 0x80u8 } else { 0x00u8 };
    let tc = rel_tc.to_be_bytes();
    [0x80 | track_num, tc[0], tc[1], flags]
}

pub fn encode_webm_bytes(
    project: &Project,
    scale: u32,
    start_frame: usize,
    end_frame: usize,
    bg_rgb: [u8; 3],
    quality: WebmQuality,
    loops: u32,
) -> Result<Vec<u8>, String> {
    let scale = scale.clamp(1, 16);
    let loops = loops.clamp(1, 20);
    let total_frames = project.metadata.frame_count.max(1) as usize;
    let start = start_frame.min(total_frames - 1);
    let end = end_frame.clamp(start, total_frames - 1);

    let fw = project.metadata.frame_width.max(1);
    let fh = project.metadata.frame_height.max(1);
    let out_w = fw
        .checked_mul(scale)
        .ok_or_else(|| "WebM output width overflow".to_string())?;
    let out_h = fh
        .checked_mul(scale)
        .ok_or_else(|| "WebM output height overflow".to_string())?;
    if out_w > 2048 || out_h > 2048 {
        return Err(format!(
            "WebM export dimensions {out_w}x{out_h} exceed maximum supported 2048x2048"
        ));
    }

    let fps = project.metadata.fps.max(1) as f64;
    let frame_base_ms = 1000.0 / fps;
    let composited = project.composited_atlas_rgba();
    let qindex = quality.qindex();

    // Pre-encode each unique frame in range once and reuse across loops
    let mut cached_frames: Vec<(Vec<u8>, u64)> = Vec::with_capacity(end - start + 1);
    for f_idx in start..=end {
        let (ox, oy) = project.metadata.frame_origin(f_idx);
        let mut scaled_rgba = vec![0u8; (out_w as usize) * (out_h as usize) * 4];
        for sy in 0..out_h {
            let src_y = oy + (sy / scale);
            for sx in 0..out_w {
                let src_x = ox + (sx / scale);
                if src_x < composited.width() && src_y < composited.height() {
                    let p = composited.get_pixel(src_x, src_y).0;
                    let dst = ((sy * out_w + sx) * 4) as usize;
                    scaled_rgba[dst..dst + 4].copy_from_slice(&p);
                }
            }
        }
        let vp8_bytes = encode_vp8_keyframe(out_w, out_h, &scaled_rgba, bg_rgb, qindex)?;
        let hold = project
            .metadata
            .frames
            .get(f_idx)
            .map(|f| f.hold_multiplier.max(1))
            .unwrap_or(1) as f64;
        let dur_ms = (frame_base_ms * hold).round().max(1.0) as u64;
        cached_frames.push((vp8_bytes, dur_ms));
    }

    // Build EBML Header
    let mut ebml_body = Vec::new();
    write_uint_element(&mut ebml_body, &[0x42, 0x86], 1); // EBMLVersion = 1
    write_uint_element(&mut ebml_body, &[0x42, 0xF7], 1); // EBMLReadVersion = 1
    write_uint_element(&mut ebml_body, &[0x42, 0xF2], 4); // EBMLMaxIDLength = 4
    write_uint_element(&mut ebml_body, &[0x42, 0xF3], 8); // EBMLMaxSizeLength = 8
    write_element(&mut ebml_body, &[0x42, 0x82], b"webm"); // DocType
    write_uint_element(&mut ebml_body, &[0x42, 0x87], 2); // DocTypeVersion = 2
    write_uint_element(&mut ebml_body, &[0x42, 0x85], 2); // DocTypeReadVersion = 2

    // Build Clusters (split whenever relative timecode exceeds 30,000 ms)
    let mut clusters_bytes = Vec::new();
    let mut cluster_body = Vec::new();
    let mut cluster_tc: u64 = 0;
    let mut cur_tc: u64 = 0;

    for _ in 0..loops {
        for (vp8_bytes, dur_ms) in &cached_frames {
            if cur_tc.saturating_sub(cluster_tc) > 30_000 && !cluster_body.is_empty() {
                write_element(&mut clusters_bytes, &[0x1F, 0x43, 0xB6, 0x75], &cluster_body);
                cluster_body.clear();
                cluster_tc = cur_tc;
            }
            if cluster_body.is_empty() {
                write_uint_element(&mut cluster_body, &[0xE7], cluster_tc); // Timecode
            }
            let rel_tc = (cur_tc - cluster_tc) as i16;
            let mut block = Vec::with_capacity(4 + vp8_bytes.len());
            block.extend_from_slice(&encode_simple_block_header(1, rel_tc, true));
            block.extend_from_slice(vp8_bytes);
            write_element(&mut cluster_body, &[0xA3], &block); // SimpleBlock
            cur_tc += *dur_ms;
        }
    }
    if !cluster_body.is_empty() {
        write_element(&mut clusters_bytes, &[0x1F, 0x43, 0xB6, 0x75], &cluster_body);
    }

    // Build Info
    let mut info_body = Vec::new();
    write_uint_element(&mut info_body, &[0x2A, 0xD7, 0xB1], 1_000_000); // TimecodeScale = 1 ms
    write_element(&mut info_body, &[0x44, 0x89], &(cur_tc as f64).to_be_bytes()); // Duration
    write_element(&mut info_body, &[0x4D, 0x80], b"OniAnvil"); // MuxingApp
    write_element(&mut info_body, &[0x57, 0x41], b"OniAnvil"); // WritingApp

    // Build Tracks -> TrackEntry (TrackNumber=1, Type=1 Video, CodecID="V_VP8", PixelWidth/Height)
    let mut video_body = Vec::new();
    write_uint_element(&mut video_body, &[0xB0], u64::from(out_w));
    write_uint_element(&mut video_body, &[0xBA], u64::from(out_h));

    let mut track_entry = Vec::new();
    write_uint_element(&mut track_entry, &[0xD7], 1); // TrackNumber
    write_uint_element(&mut track_entry, &[0x73, 0xC5], 1); // TrackUID
    write_uint_element(&mut track_entry, &[0x83], 1); // TrackType = video
    write_element(&mut track_entry, &[0x86], b"V_VP8"); // CodecID
    write_element(&mut track_entry, &[0xE0], &video_body); // Video

    let mut tracks_body = Vec::new();
    write_element(&mut tracks_body, &[0xAE], &track_entry);

    // Assemble Segment
    let mut segment_body = Vec::with_capacity(info_body.len() + tracks_body.len() + clusters_bytes.len() + 64);
    write_element(&mut segment_body, &[0x15, 0x49, 0xA9, 0x66], &info_body); // Info
    write_element(&mut segment_body, &[0x16, 0x54, 0xAE, 0x6B], &tracks_body); // Tracks
    segment_body.extend_from_slice(&clusters_bytes);

    let mut out = Vec::with_capacity(32 + ebml_body.len() + segment_body.len());
    write_element(&mut out, &[0x1A, 0x45, 0xDF, 0xA3], &ebml_body); // EBML
    write_element(&mut out, &[0x18, 0x53, 0x80, 0x67], &segment_body); // Segment
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::metadata::ProjectMetadata;

    fn wrap_vp8_in_webp_container(vp8: &[u8]) -> Vec<u8> {
        let padded_len = vp8.len() + (vp8.len() & 1);
        let riff_size = (4 + 8 + padded_len) as u32;
        let mut out = Vec::with_capacity(20 + padded_len);
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&riff_size.to_le_bytes());
        out.extend_from_slice(b"WEBPVP8 ");
        out.extend_from_slice(&(vp8.len() as u32).to_le_bytes());
        out.extend_from_slice(vp8);
        if vp8.len() & 1 == 1 {
            out.push(0);
        }
        out
    }

    #[test]
    fn test_vp8_keyframe_decodes_via_image_webp() {
        for (w, h) in [(32u32, 32u32), (20u32, 14u32)] {
            let mut rgba = vec![0u8; (w * h * 4) as usize];
            for y in 0..h {
                for x in 0..w {
                    let idx = ((y * w + x) * 4) as usize;
                    if x < w / 2 {
                        rgba[idx..idx + 4].copy_from_slice(&[220, 40, 40, 255]);
                    } else {
                        rgba[idx..idx + 4].copy_from_slice(&[30, 80, 220, 255]);
                    }
                }
            }
            let vp8 = encode_vp8_keyframe(w, h, &rgba, [0, 0, 0], 4).expect("VP8 encode");
            let webp = wrap_vp8_in_webp_container(&vp8);
            let decoded = image::load_from_memory_with_format(&webp, image::ImageFormat::WebP)
                .expect("image-webp must decode encoded VP8 keyframe")
                .to_rgba8();

            assert_eq!(decoded.width(), w);
            assert_eq!(decoded.height(), h);
            let left_px = decoded.get_pixel(2, h / 2).0;
            let right_px = decoded.get_pixel(w - 3, h / 2).0;
            assert!(
                left_px[0] > 160 && left_px[2] < 90,
                "Expected red left half, got {left_px:?}"
            );
            assert!(
                right_px[2] > 160 && right_px[0] < 90,
                "Expected blue right half, got {right_px:?}"
            );
        }
    }

    #[test]
    fn test_encode_webm_bytes_structure_and_blocks() {
        let mut meta = ProjectMetadata::new_config("webm_test".to_string(), 16, 16, 3, 3, None);
        meta.fps = 12;
        meta.frames[1].hold_multiplier = 2;
        let mut proj = Project::new(meta);

        let colors = [[240, 60, 60, 255], [60, 220, 60, 255], [60, 100, 240, 255]];
        for (f, col) in colors.iter().enumerate() {
            let (ox, oy) = proj.metadata.frame_origin(f);
            for y in 0..16 {
                for x in 0..16 {
                    proj.atlas_rgba.put_pixel(ox + x, oy + y, image::Rgba(*col));
                }
            }
        }
        proj.sync_active_layer();

        let webm = encode_webm_bytes(&proj, 2, 0, 2, [24, 24, 30], WebmQuality::High, 2)
            .expect("WebM encoding should succeed");

        assert!(webm.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]), "Missing EBML header");
        assert!(webm.windows(4).any(|w| w == b"webm"), "Missing webm DocType");
        assert!(webm.windows(5).any(|w| w == b"V_VP8"), "Missing V_VP8 CodecID");

        // Extract every SimpleBlock (0xA3 + 8-byte VINT size + 4-byte block header + VP8 payload)
        let mut decoded_blocks = 0usize;
        let mut i = 0;
        while i + 13 < webm.len() {
            if webm[i] == 0xA3 && webm[i + 1] == 0x01 && webm[i + 2] == 0x00 {
                let size = u64::from_be_bytes(webm[i + 1..i + 9].try_into().unwrap())
                    & 0x00FF_FFFF_FFFF_FFFF;
                let payload_start = i + 9;
                let payload_end = payload_start + size as usize;
                if payload_end <= webm.len() && size > 10 && webm[payload_start] == 0x81 {
                    let vp8 = &webm[payload_start + 4..payload_end];
                    let webp = wrap_vp8_in_webp_container(vp8);
                    let img = image::load_from_memory_with_format(&webp, image::ImageFormat::WebP)
                        .expect("Each SimpleBlock VP8 payload must decode cleanly");
                    assert_eq!(img.width(), 32);
                    assert_eq!(img.height(), 32);
                    decoded_blocks += 1;
                    i = payload_end;
                    continue;
                }
            }
            i += 1;
        }
        assert_eq!(decoded_blocks, 6, "Expected 3 frames * 2 loops = 6 SimpleBlocks");
    }
}
