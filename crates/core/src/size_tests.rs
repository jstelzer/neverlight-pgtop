use super::*;

#[test]
fn sizes_count_in_1024s_whichever_way_the_unit_is_written() {
    for (written, bytes) in [
        ("16GiB", 16u64 << 30),
        ("16GB", 16 << 30),
        ("16G", 16 << 30),
        ("512MB", 512 << 20),
        ("512MiB", 512 << 20),
        ("2TiB", 2 << 40),
        ("64kB", 64 << 10),
        (" 4096 ", 4096),
        ("4096B", 4096),
    ] {
        let size: ByteSize = written.parse().unwrap();
        assert_eq!(size.bytes(), bytes, "{written}");
        assert_eq!(size.to_string(), written.trim(), "kept as written");
    }
}

#[test]
fn what_isnt_a_size_is_refused() {
    for bad in [
        "",
        "GB",
        "16 parsecs",
        "1.5GB",
        "-1GB",
        "0GB",
        "99999999999TB",
        "16gb",
    ] {
        assert!(bad.parse::<ByteSize>().is_err(), "{bad:?}");
    }
}

#[test]
fn sizes_round_trip_through_the_config_as_written() {
    let size: ByteSize = serde_json::from_str("\"16GiB\"").unwrap();
    assert_eq!(size.bytes(), 16 << 30);
    assert_eq!(serde_json::to_string(&size).unwrap(), "\"16GiB\"");
    assert!(serde_json::from_str::<ByteSize>("\"lots\"").is_err());
}
