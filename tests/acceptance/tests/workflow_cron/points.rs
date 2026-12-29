//! Test cases, “Fire times: single calls” (cases 100 to 174): one row of the specification,
//! section 6.5, each. The call of the row on `tt(expression, zone)` gives its result; an
//! interval is compared by its `start()` and its `end()`.
//!
//! A line of the list below is the number of the case and the row. The row itself, with its
//! zone, its expression, its call and its result, is in `table_6_5`. A comment is a row of the
//! table of the test cases: the rows, what they show and their statements.

use crate::support::check_point_case;

macro_rules! point_cases {
    ($($name:ident: $case:literal, $label:literal;)*) => {
        $(
            #[test]
            fn $name() {
                check_point_case($case, $label);
            }
        )*
    };
}

point_cases! {
    // PT1 to PT6: An argument one millisecond before, at and after a fire time (T1, T2, T5).
    case_100_point_pt1: 100, "PT1";
    case_101_point_pt2: 101, "PT2";
    case_102_point_pt3: 102, "PT3";
    case_103_point_pt4: 103, "PT4";
    case_104_point_pt5: 104, "PT5";
    case_105_point_pt6: 105, "PT6";
    // PT7 to PT9: The interval of a scheduled run and of a manual run (T3, R3).
    case_106_point_pt7: 106, "PT7";
    case_107_point_pt8: 107, "PT8";
    case_108_point_pt9: 108, "PT9";
    // PT10 to PT12: An argument between two fire times (T1 to T3).
    case_109_point_pt10: 109, "PT10";
    case_110_point_pt11: 110, "PT11";
    case_111_point_pt12: 111, "PT12";
    // PT13 to PT15: Eight years between two fire times (B2, C9, T3).
    case_112_point_pt13: 112, "PT13";
    case_113_point_pt14: 113, "PT14";
    case_114_point_pt15: 114, "PT15";
    // PT16 to PT21: A time of day in a gap (F5, F10, T3).
    case_115_point_pt16: 115, "PT16";
    case_116_point_pt17: 116, "PT17";
    case_117_point_pt18: 117, "PT18";
    case_118_point_pt19: 118, "PT19";
    case_119_point_pt20: 119, "PT20";
    case_120_point_pt21: 120, "PT21";
    // PT22 to PT27: A time of day that happens twice (F5, F10, T4).
    case_121_point_pt22: 121, "PT22";
    case_122_point_pt23: 122, "PT23";
    case_123_point_pt24: 123, "PT24";
    case_124_point_pt25: 124, "PT25";
    case_125_point_pt26: 125, "PT26";
    case_126_point_pt27: 126, "PT27";
    // PT28 to PT32: Both passes of an overlap (F5).
    case_127_point_pt28: 127, "PT28";
    case_128_point_pt29: 128, "PT29";
    case_129_point_pt30: 129, "PT30";
    case_130_point_pt31: 130, "PT31";
    case_131_point_pt32: 131, "PT32";
    // PT33 to PT39: Round the clock, in an overlap and in a gap (F3).
    case_132_point_pt33: 132, "PT33";
    case_133_point_pt34: 133, "PT34";
    case_134_point_pt35: 134, "PT35";
    case_135_point_pt36: 135, "PT36";
    case_136_point_pt37: 136, "PT37";
    case_137_point_pt38: 137, "PT38";
    case_138_point_pt39: 138, "PT39";
    // PT40 to PT43: Every minute of a repeated hour; a time of day in a gap (F5, B2).
    case_139_point_pt40: 139, "PT40";
    case_140_point_pt41: 140, "PT41";
    case_141_point_pt42: 141, "PT42";
    case_142_point_pt43: 142, "PT43";
    // PT44 to PT46: A change of 30 minutes (F5, T3).
    case_143_point_pt44: 143, "PT44";
    case_144_point_pt45: 144, "PT45";
    case_145_point_pt46: 145, "PT46";
    // PT47 to PT50: A day that does not exist (F5, T3).
    case_146_point_pt47: 146, "PT47";
    case_147_point_pt48: 147, "PT48";
    case_148_point_pt49: 148, "PT49";
    case_149_point_pt50: 149, "PT50";
    // PT51: An offset of five and a half hours (F1, T3).
    case_150_point_pt51: 150, "PT51";
    // PT52 to PT54: The example of the concept: 24, 23 and 25 hours (F10, T3).
    case_151_point_pt52: 151, "PT52";
    case_152_point_pt53: 152, "PT53";
    case_153_point_pt54: 153, "PT54";
    // PT55 to PT56: The zone of the example of the concept, in a gap and in an overlap (F5).
    case_154_point_pt55: 154, "PT55";
    case_155_point_pt56: 155, "PT56";
    // PT57 to PT66: The start of the range (F8, T6).
    case_156_point_pt57: 156, "PT57";
    case_157_point_pt58: 157, "PT58";
    case_158_point_pt59: 158, "PT59";
    case_159_point_pt60: 159, "PT60";
    case_160_point_pt61: 160, "PT61";
    case_161_point_pt62: 161, "PT62";
    case_162_point_pt63: 162, "PT63";
    case_163_point_pt64: 163, "PT64";
    case_164_point_pt65: 164, "PT65";
    case_165_point_pt66: 165, "PT66";
    // PT67 to PT75: The end of the range (F8, T6, T9).
    case_166_point_pt67: 166, "PT67";
    case_167_point_pt68: 167, "PT68";
    case_168_point_pt69: 168, "PT69";
    case_169_point_pt70: 169, "PT70";
    case_170_point_pt71: 170, "PT71";
    case_171_point_pt72: 171, "PT72";
    case_172_point_pt73: 172, "PT73";
    case_173_point_pt74: 173, "PT74";
    case_174_point_pt75: 174, "PT75";
}
