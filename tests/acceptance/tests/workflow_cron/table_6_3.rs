//! The specification, section 6.3, “Zone names”: the two tables, row for row and in their
//! order. A text is written as the Rust string literal of the table.
//!
//! No name of the last paragraph of that section is here: what a system folder holds besides
//! the IANA names depends on the system (design review 1, “For the acceptance test author”).

/// The first table: a text that is accepted on a system with the IANA time zone database of
/// the release 2022b or a later one, and the `name()` of its zone.
pub const ZONES_ACCEPTED: &[(&str, &str)] = &[
    ("UTC", "UTC"),
    ("utc", "UTC"),
    ("Utc", "UTC"),
    ("Etc/UTC", "Etc/UTC"),
    ("Europe/Kyiv", "Europe/Kyiv"),
    ("europe/kyiv", "Europe/Kyiv"),
    ("EUROPE/KYIV", "Europe/Kyiv"),
    ("Europe/London", "Europe/London"),
    ("Europe/Warsaw", "Europe/Warsaw"),
    ("America/New_York", "America/New_York"),
    ("america/new_york", "America/New_York"),
    ("Australia/Lord_Howe", "Australia/Lord_Howe"),
    ("America/Sao_Paulo", "America/Sao_Paulo"),
    ("Asia/Kolkata", "Asia/Kolkata"),
    ("Pacific/Apia", "Pacific/Apia"),
    ("Africa/Monrovia", "Africa/Monrovia"),
];

/// The second table: a text that is refused with `ZoneError::Unknown` on every system that has
/// a database, and the `Display` text of the error.
pub const ZONES_REFUSED: &[(&str, &str)] = &[
    (
        "",
        r#"the time zone "" is not in the time zone database of the system"#,
    ),
    (
        " ",
        r#"the time zone " " is not in the time zone database of the system"#,
    ),
    (
        "Europe/Kyiv ",
        r#"the time zone "Europe/Kyiv " is not in the time zone database of the system"#,
    ),
    (
        " Europe/Kyiv",
        r#"the time zone " Europe/Kyiv" is not in the time zone database of the system"#,
    ),
    (
        "Europe/ Kyiv",
        r#"the time zone "Europe/ Kyiv" is not in the time zone database of the system"#,
    ),
    (
        "Europe/Kyiv\n",
        r#"the time zone "Europe/Kyiv\n" is not in the time zone database of the system"#,
    ),
    (
        "Europe/Kyiv\0",
        r#"the time zone "Europe/Kyiv\0" is not in the time zone database of the system"#,
    ),
    (
        "a\0b",
        r#"the time zone "a\0b" is not in the time zone database of the system"#,
    ),
    (
        "\u{2028}",
        r#"the time zone "\u{2028}" is not in the time zone database of the system"#,
    ),
    (
        "+02:00",
        r#"the time zone "+02:00" is not in the time zone database of the system"#,
    ),
    (
        "-05:00",
        r#"the time zone "-05:00" is not in the time zone database of the system"#,
    ),
    (
        "+0200",
        r#"the time zone "+0200" is not in the time zone database of the system"#,
    ),
    (
        "UTC+2",
        r#"the time zone "UTC+2" is not in the time zone database of the system"#,
    ),
    (
        "UTC+02:00",
        r#"the time zone "UTC+02:00" is not in the time zone database of the system"#,
    ),
    (
        "GMT+2",
        r#"the time zone "GMT+2" is not in the time zone database of the system"#,
    ),
    (
        "Z",
        r#"the time zone "Z" is not in the time zone database of the system"#,
    ),
    (
        "EST5EDT,M3.2.0,M11.1.0",
        r#"the time zone "EST5EDT,M3.2.0,M11.1.0" is not in the time zone database of the system"#,
    ),
    (
        "<+03>-3",
        r#"the time zone "<+03>-3" is not in the time zone database of the system"#,
    ),
    (
        "Mars/Olympus",
        r#"the time zone "Mars/Olympus" is not in the time zone database of the system"#,
    ),
    (
        "Nowhere/None",
        r#"the time zone "Nowhere/None" is not in the time zone database of the system"#,
    ),
    (
        "Etc/Unknown",
        r#"the time zone "Etc/Unknown" is not in the time zone database of the system"#,
    ),
    (
        "etc/unknown",
        r#"the time zone "etc/unknown" is not in the time zone database of the system"#,
    ),
    (
        "Europe",
        r#"the time zone "Europe" is not in the time zone database of the system"#,
    ),
    (
        "../../../etc/passwd",
        r#"the time zone "../../../etc/passwd" is not in the time zone database of the system"#,
    ),
    (
        "/usr/share/zoneinfo/Europe/Kyiv",
        r#"the time zone "/usr/share/zoneinfo/Europe/Kyiv" is not in the time zone database of the system"#,
    ),
    (
        "Europe/../Europe/Kyiv",
        r#"the time zone "Europe/../Europe/Kyiv" is not in the time zone database of the system"#,
    ),
    (
        "./Europe/Kyiv",
        r#"the time zone "./Europe/Kyiv" is not in the time zone database of the system"#,
    ),
    (
        "Europe//Kyiv",
        r#"the time zone "Europe//Kyiv" is not in the time zone database of the system"#,
    ),
    (
        "Europe\\Kyiv",
        r#"the time zone "Europe\\Kyiv" is not in the time zone database of the system"#,
    ),
];
