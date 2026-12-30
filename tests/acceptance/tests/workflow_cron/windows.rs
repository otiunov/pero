//! Test cases, “Fire times: the windows” (cases 21 to 99): the recipe of a window on each of
//! the 79 windows of the specification, section 6.4.
//!
//! A line of the list below is a row of the table of the test cases: the number of the case,
//! the window, its expression, its zone and its number of fire times. The window itself, with
//! its two moments and its rows, is in `table_6_4`; `support::check_window_case` holds the
//! two against each other and runs the recipe (`support::check_window`).

use crate::support::check_window_case;

macro_rules! window_cases {
    ($($name:ident: $case:literal, $label:literal, $cron:literal, $zone:literal, $count:literal;)*) => {
        $(
            #[test]
            fn $name() {
                check_window_case($case, $label, $cron, $zone, $count);
            }
        )*
    };
}

window_cases! {
    case_021_window_utc_1: 21, "UTC-1", "0 3 * * *", "UTC", 3;
    case_022_window_utc_2: 22, "UTC-2", "*/15 * * * *", "UTC", 5;
    case_023_window_utc_3: 23, "UTC-3", "0 9-17/4 * * 1-5", "UTC", 6;
    case_024_window_utc_4: 24, "UTC-4", "0 0 1 * 1", "UTC", 7;
    case_025_window_utc_5: 25, "UTC-5", "0 0 1-31 * 1", "UTC", 4;
    case_026_window_utc_6: 26, "UTC-6", "0 0 1 * 0-6", "UTC", 3;
    case_027_window_utc_7: 27, "UTC-7", "0 0 */10 * 5", "UTC", 6;
    case_028_window_utc_8: 28, "UTC-8", "0 0 31 * *", "UTC", 5;
    case_029_window_utc_9: 29, "UTC-9", "0 0 29 2 *", "UTC", 3;
    case_030_window_utc_10: 30, "UTC-10", "0 0 29 2 *", "UTC", 3;
    case_031_window_utc_11: 31, "UTC-11", "59 23 31 12 *", "UTC", 3;
    case_032_window_utc_12: 32, "UTC-12", "30 6 * 3 5", "UTC", 6;
    case_033_window_utc_13: 33, "UTC-13", "0 12 * * 0", "UTC", 4;
    case_034_window_utc_14: 34, "UTC-14", "0,30 22-23 28-29 2 *", "UTC", 12;
    case_035_window_utc_15: 35, "UTC-15", "0 0 30 2 1", "UTC", 4;
    case_036_window_utc_16: 36, "UTC-16", "0 0 29-31 2 *", "UTC", 2;
    case_037_window_utc_17: 37, "UTC-17", "0 0 31 2,3 *", "UTC", 2;
    case_038_window_waw_1: 38, "WAW-1", "0 3 * * *", "Europe/Warsaw", 3;
    case_039_window_waw_2: 39, "WAW-2", "0 3 * * *", "Europe/Warsaw", 3;
    case_040_window_waw_3: 40, "WAW-3", "30 2 * * *", "Europe/Warsaw", 3;
    case_041_window_waw_4: 41, "WAW-4", "30 2 * * *", "Europe/Warsaw", 3;
    case_042_window_kyiv_1: 42, "KYIV-1", "0 3 * * *", "Europe/Kyiv", 3;
    case_043_window_kyiv_2: 43, "KYIV-2", "30 3 * * *", "Europe/Kyiv", 3;
    case_044_window_kyiv_3: 44, "KYIV-3", "0 4 * * *", "Europe/Kyiv", 3;
    case_045_window_kyiv_4: 45, "KYIV-4", "0 3 * * *", "Europe/Kyiv", 3;
    case_046_window_kyiv_5: 46, "KYIV-5", "30 3 * * *", "Europe/Kyiv", 3;
    case_047_window_kyiv_6: 47, "KYIV-6", "0 4 * * *", "Europe/Kyiv", 3;
    case_048_window_kyiv_7: 48, "KYIV-7", "0 * * * *", "Europe/Kyiv", 23;
    case_049_window_kyiv_8: 49, "KYIV-8", "0 * * * *", "Europe/Kyiv", 25;
    case_050_window_kyiv_9: 50, "KYIV-9", "*/15 * * * *", "Europe/Kyiv", 92;
    case_051_window_kyiv_10: 51, "KYIV-10", "*/15 * * * *", "Europe/Kyiv", 100;
    case_052_window_kyiv_11: 52, "KYIV-11", "30 * * * *", "Europe/Kyiv", 23;
    case_053_window_kyiv_12: 53, "KYIV-12", "30 * * * *", "Europe/Kyiv", 25;
    case_054_window_kyiv_13: 54, "KYIV-13", "0 3,15 * * *", "Europe/Kyiv", 5;
    case_055_window_kyiv_14: 55, "KYIV-14", "0 3,15 * * *", "Europe/Kyiv", 3;
    case_056_window_kyiv_15: 56, "KYIV-15", "*/20 3 * * *", "Europe/Kyiv", 4;
    case_057_window_kyiv_16: 57, "KYIV-16", "*/20 3 * * *", "Europe/Kyiv", 6;
    case_058_window_kyiv_17: 58, "KYIV-17", "0 0-22 * * *", "Europe/Kyiv", 4;
    case_059_window_kyiv_18: 59, "KYIV-18", "0 0-23 * * *", "Europe/Kyiv", 5;
    case_060_window_kyiv_19: 60, "KYIV-19", "0 3 31 3 *", "Europe/Kyiv", 3;
    case_061_window_lon_1: 61, "LON-1", "30 1 * * *", "Europe/London", 3;
    case_062_window_lon_2: 62, "LON-2", "30 1 * * *", "Europe/London", 3;
    case_063_window_lon_3: 63, "LON-3", "0 1 * * *", "Europe/London", 3;
    case_064_window_lon_4: 64, "LON-4", "0 * * * *", "Europe/London", 23;
    case_065_window_lon_5: 65, "LON-5", "0 * * * *", "Europe/London", 25;
    case_066_window_ny_1: 66, "NY-1", "30 2 * * *", "America/New_York", 3;
    case_067_window_ny_2: 67, "NY-2", "30 1 * * *", "America/New_York", 3;
    case_068_window_ny_3: 68, "NY-3", "0 2,14 * * *", "America/New_York", 4;
    case_069_window_ny_4: 69, "NY-4", "0 */2 * * *", "America/New_York", 5;
    case_070_window_ny_5: 70, "NY-5", "0 * * * *", "America/New_York", 23;
    case_071_window_ny_6: 71, "NY-6", "0 * * * *", "America/New_York", 25;
    case_072_window_ny_7: 72, "NY-7", "*/15 * * * *", "America/New_York", 92;
    case_073_window_ny_8: 73, "NY-8", "*/15 * * * *", "America/New_York", 100;
    case_074_window_ny_9: 74, "NY-9", "30 * * * *", "America/New_York", 4;
    case_075_window_ny_10: 75, "NY-10", "30 * * * *", "America/New_York", 4;
    case_076_window_ny_11: 76, "NY-11", "0 0 * * *", "America/New_York", 4;
    case_077_window_lhi_1: 77, "LHI-1", "15 2 * * *", "Australia/Lord_Howe", 3;
    case_078_window_lhi_2: 78, "LHI-2", "45 1 * * *", "Australia/Lord_Howe", 3;
    case_079_window_lhi_3: 79, "LHI-3", "0 * * * *", "Australia/Lord_Howe", 23;
    case_080_window_lhi_4: 80, "LHI-4", "0 * * * *", "Australia/Lord_Howe", 24;
    case_081_window_lhi_5: 81, "LHI-5", "30 * * * *", "Australia/Lord_Howe", 25;
    case_082_window_lhi_6: 82, "LHI-6", "30 * * * *", "Australia/Lord_Howe", 24;
    case_083_window_lhi_7: 83, "LHI-7", "*/15 * * * *", "Australia/Lord_Howe", 94;
    case_084_window_lhi_8: 84, "LHI-8", "*/15 * * * *", "Australia/Lord_Howe", 98;
    case_085_window_sao_1: 85, "SAO-1", "0 0 * * *", "America/Sao_Paulo", 3;
    case_086_window_sao_2: 86, "SAO-2", "30 23 * * *", "America/Sao_Paulo", 3;
    case_087_window_sao_3: 87, "SAO-3", "0 0 * * *", "America/Sao_Paulo", 4;
    case_088_window_sao_4: 88, "SAO-4", "0 * * * *", "America/Sao_Paulo", 24;
    case_089_window_kol_1: 89, "KOL-1", "0 3 * * *", "Asia/Kolkata", 3;
    case_090_window_kol_2: 90, "KOL-2", "0 * * * *", "Asia/Kolkata", 4;
    case_091_window_kol_3: 91, "KOL-3", "0 0 1 1 *", "Asia/Kolkata", 3;
    case_092_window_apia_1: 92, "APIA-1", "0 12 * * *", "Pacific/Apia", 6;
    case_093_window_apia_2: 93, "APIA-2", "0 12 30 * *", "Pacific/Apia", 3;
    case_094_window_apia_3: 94, "APIA-3", "0 12 31 12 *", "Pacific/Apia", 3;
    case_095_window_apia_4: 95, "APIA-4", "0 * * * *", "Pacific/Apia", 7;
    case_096_window_apia_5: 96, "APIA-5", "0 0 * * 5", "Pacific/Apia", 4;
    case_097_window_mon_1: 97, "MON-1", "0 3 * * *", "Africa/Monrovia", 2;
    case_098_window_end_1: 98, "END-1", "0 0 1 1 *", "UTC", 3;
    case_099_window_end_2: 99, "END-2", "0 3 * * *", "UTC", 2;
}
