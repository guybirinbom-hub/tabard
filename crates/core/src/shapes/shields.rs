//! Shields, historical and fanciful. Coordinates: half the width is 50.

use super::{draw, ellipse, half, whole, Drawn, Entry, Size};

const GROUP: &str = "Shields";

/// The first entry is the fallback for unknown ids.
pub(super) const ENTRIES: &[Entry] = &[
    // The slightly dished top and swelling flanks of 14th century work.
    half("heater", "Heater", "M0 0C17 2.3 34 2 50 0C50.9 19.5 52 43.4 48.9 63.8C44.5 92.2 25 113.8 0 127.4", 54.0),
    half("heater_straight", "Straight heater", "M0 0H50C50.4 21 50.2 40 46 57C39.5 83 21 104 0 117", 50.0),
    half("heater_long", "Early heater", "M0 0H50C51 32 48 59 38.5 83C28.5 108 13 128 0 141", 54.0),
    half("kite", "Kite", "M0 0C32 0 50 15 50 41C50 78 20 128 0 164", 55.0),
    half("norman", "Norman kite", "M0 0C19 0 38 3 50 10C50 54 25 120 0 160", 56.0),
    draw("round", "Round", GROUP, None, None, |s| ellipse(s.w, s.h)),
    draw("oval", "Oval", GROUP, None, Some("Length"), oval),
    half("lozenge", "Lozenge", "M0 0L50 60L0 120", 60.0),
    half("french_modern", "French modern", "M0 0H50V95C50 103.5 46.5 107 38 107H18C8.5 107 2.5 109.5 0 116", 53.0),
    half("french_old", "Old French", "M0 0H50V58C50 88 28 106 0 119", 53.0),
    half("english", "English", "M0 0H50C48.5 5 43.5 7 43.5 15V88C43.5 97.5 40 101 31 101H16C8 101 2 103.5 0 110", 50.0),
    half("spanish", "Spanish", "M0 0H50V77C50 104 29 118 0 118", 56.0),
    half("portuguese", "Portuguese", "M0 0H50V60C50 87.6 27.6 110 0 110", 52.0),
    half("swiss", "Swiss", "M0 0C6 6.5 15 10 25 10C35 10 44 6.5 50 0C48 14 49.5 32 49.5 50C49.5 85 27 106 0 121", 57.0),
    half("italian", "Italian horse-head", "M0 5C9 5 17 3 23 -3C27 5 34 9 43 9C39.5 17 39.5 24 43 32C48 42 50 49 49.5 59C48 80 33 89 29 105C26.5 115 29 121 24 127C18 133 7 133 0 140", 53.0),
    half("polish", "Polish", "M0 5C8 5 11 0 19 0C26 0 27 5 34 5C41 5 45 1 48 -5C48.5 7 40 13 40 23C40 35 50 39 50 58C50 87 20 93 0 112", 56.0),
    half("renaissance", "Renaissance", "M0 0C10 7 23 8 32 0C36 6 43 8.5 50 6C45 15 42.5 25 43.5 37C44.5 51 49.5 58 47.5 74C44.5 97 16 97 0 114", 54.0),
    half("tudor", "Tudor", "M0 0C4 7 11 9.5 18 8.500C24.5 7.5 28 4 30 -1C34 7 42 10.5 50 9C44.5 17 43.5 24 46 33C49 43 50 53 48 64C44 87 27 89 14 97C7 101.5 2.5 107 0 115", 55.0),
    half("baroque", "Baroque", "M0 2C7 2 12 -1 15 -7C18 -1 25 3 33 2C41 1 46 -4 51 -3C49 1 44 3 43 9C42 16 47 20 47 28C47 36 41 39 40 46C43 44 47 43.5 51 46C49.5 52 49 57 49 64C48 82 35 88 22 92C25 94 26 98 25 102C17 98 6 101 0 113", 52.0),
    half("targe", "Tilting targe", "M0 6C18 6 36 3.5 47 -3C42.5 17 42.5 33 46.5 52C52 80 33 103 0 108", 54.0),
    whole("bouche", "Bouche", "M25 1C50 5 76 5 100 0C101.5 42 102 60 93 79C84 98 67 110 50 119C33 110 16 98 7 79C1 66 0 50 0.5 35C12 38.5 23.5 33 24.5 21C25 14 22.5 8 25 1Z", (52.0, 53.0)),
    whole("german", "German tournament", "M20 3C44 9.5 70 8 95 -2C95 12 98.5 25 98.5 43C98.5 68 101 82 87 95C75 106 59 106 50 118C41 106 23 106 11 94C0 82 3 66 3 49C3 43.5 2 39.5 0 36C12 39.5 20.5 34 20.5 25C20.5 17 13 13 5 15.500C9 11 15 8 20 3Z", (51.0, 55.0)),
    whole("hungarian", "Hungarian", "M0 27C32 32 72 24 98 -3C101 32 97 82 86 110C58 116 38 116 15 110C4 88 -1 58 0 27Z", (51.0, 65.0)),
    half("ear_tipped", "Ear-tipped", "M0 8H34C42 8 47 5 50 0C50.5 22 51.5 44 47 62C41 87 22 107 0 119", 55.0),
    half("wedged", "Wedged", "M0 0H34C36 8 42 13.5 50 14.500C50 34 51 48 47 63C41 86 22 106 0 119", 52.0),
    half("gothic", "Gothic", "M0 -9C2.5 1 11 5 24 5C35 5 44 2.5 50 -4C46.5 9 45.5 20 45.5 32C45.5 72 37 98 0 121", 54.0),
    half("victorian", "Victorian", "M0 -3C5 3 10 5 17 5C26 5 31 0 38 0C43 0 47 3 50 8C45.5 10 43.5 15 43.5 21C43.5 32 48.5 42 48.5 60C48.5 87 21 91 0 111", 53.0),
    half("american", "American", "M0 5C10 5 18 3.5 24.5 -1C30 5 37 7.5 44 4L50 14C45 22 44.5 30 45.5 40C48.5 70 41 95 0 111", 55.0),
    half("police", "Police badge", "M0 -5C5 3.5 12 6 19 4.500C25 3 28.5 -1.5 30.5 -7C34.5 1 41 4.5 49 3.500C44.5 12 45 18.5 47.5 26C51 37 48 44 45.5 53C40 76 17 84 0 104", 49.0),
    half("interstate", "Highway shield", "M0 4C12 5 24 3 33 -2C39 2 44 7 47 13C49 24 50 34 50 43C49 73 30 93 0 104", 54.0),
    half("scutum", "Roman scutum", "M0 0C18 0 33 1.5 43 4.500C47.5 28 50 50 50 72C50 94 47.5 116 43 139.500C33 142.5 18 144 0 144", 72.0),
    half("pavise", "Pavise", "M0 0C27 0 43 8 47 26C52 53 49.5 88 43 131C30 133 14 134 0 134", 64.0),
    half("boeotian", "Boeotian", "M0 0C33 0 50 22 50 43C50 50 46 53 41 54.500C35.5 56.5 35.5 63.5 41 65.500C46 67 50 70 50 77C50 98 33 120 0 120", 60.0),
    half("pelta", "Pelta", "M0 12C2.5 21 9 26.5 19 26C32 25 40 14 46 0C52 15 51.5 32 45 47C37 65 19 75 0 75", 48.0),
    half("adarga", "Moorish adarga", "M0 6C5 -1 14 -4 24 -4C42 -4 50 18 50 51C50 85 42 107 24 107C14 107 5 104 0 97", 51.0),
    half("egyptian", "Egyptian", "M0 0C29 0 44 14 44 42C44 70 46.5 98 50 126C34 129 16 130 0 130", 66.0),
    half("nguni", "Nguni", "M0 0C17 11 50 43 50 80C50 117 17 149 0 160", 80.0),
    half("elven", "Elven", "M0 0C3 13 12 19 24 17.500C36 16 45 9 50 -2C52 17 40 27 38 43C35.5 63 42 74 32 96C23 116 7 130 0 152", 60.0),
    half("dwarven", "Dwarven", "M0 0H13L18 6H36L50 20V72L42 82V92L18 114H0", 56.0),
    half("orcish", "Orcish", "M0 10L8 4C12 14 22 13 30 4C35 -2 39 -8 41 -16C42 0 45 10 51 17C46 26 45 36 47 47L39 50C46 56 47 64 45 71C41 84 33 92 22 97C17 106 8 118 0 134", 54.0),
    half("dragon_scale", "Dragon wing", "M0 0C4 10 14 14 25 10C35 6 43 -1 50 -12C50 4 47 12 50 26C44 29 42 34 46 48C39 50 36 56 38 70C30 72 26 78 26 91C16 95 6 106 0 124", 47.0),
    half("starship", "Starship plate", "M0 0H33L50 17V71L40 81V88L27 101H16L10 109H0", 53.0),
];

fn oval(s: Size) -> Drawn {
    ellipse(s.w, s.w * 1.25f64.powf(s.param * 2.0))
}
