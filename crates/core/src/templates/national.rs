//! National flags, drawn to their official construction sheets: every helper works in the units
//! of the sheet, so the numbers can be checked against it.

use super::build::*;
use super::Row;
use crate::model::*;

const WHITE: u32 = 0xffffff;
const BLACK: u32 = 0x000000;

/// Alphabetical by name.
pub const LIST: &[Row] = &[
    ("flag_albania", "Albania", "europe eagle double-headed", albania),
    ("flag_algeria", "Algeria", "africa crescent star", algeria),
    ("flag_argentina", "Argentina", "america sun of may", argentina),
    ("flag_australia", "Australia", "oceania southern cross union jack stars", australia),
    ("flag_austria", "Austria", "europe stripes", || fess("Austria", 3.0, 2.0, &[(1.0, 0xc8102e), (1.0, WHITE), (1.0, 0xc8102e)])),
    ("flag_bahamas", "Bahamas", "america caribbean triangle", bahamas),
    ("flag_bahrain", "Bahrain", "asia gulf serrated zigzag", bahrain),
    ("flag_bangladesh", "Bangladesh", "asia disc sun", bangladesh),
    ("flag_belgium", "Belgium", "europe tricolour", || pale("Belgium", 15.0, 13.0, &[(1.0, 0x1d1b1a), (1.0, 0xffcd00), (1.0, 0xc8102e)])),
    ("flag_bhutan", "Bhutan", "asia dragon druk", bhutan),
    ("flag_bosnia", "Bosnia and Herzegovina", "europe stars triangle", bosnia),
    ("flag_botswana", "Botswana", "africa stripes", botswana),
    ("flag_brazil", "Brazil", "america stars lozenge ordem e progresso", brazil),
    ("flag_bulgaria", "Bulgaria", "europe tricolour", || fess("Bulgaria", 5.0, 3.0, &[(1.0, WHITE), (1.0, 0x00966e), (1.0, 0xd62612)])),
    ("flag_burundi", "Burundi", "africa saltire stars", burundi),
    ("flag_cameroon", "Cameroon", "africa tricolour star", cameroon),
    ("flag_canada", "Canada", "america maple leaf", canada),
    ("flag_cape_verde", "Cape Verde", "africa atlantic stars ring", cape_verde),
    ("flag_chile", "Chile", "america star", chile),
    ("flag_china", "China", "asia stars", china),
    ("flag_colombia", "Colombia", "america tricolour", || fess("Colombia", 3.0, 2.0, &[(2.0, 0xffcd00), (1.0, 0x003087), (1.0, 0xc8102e)])),
    ("flag_comoros", "Comoros", "africa crescent stars triangle", comoros),
    ("flag_congo", "Congo", "africa diagonal", congo),
    ("flag_cuba", "Cuba", "america caribbean lone star triangle", cuba),
    ("flag_czechia", "Czechia", "europe triangle czech republic", czechia),
    ("flag_denmark", "Denmark", "europe nordic cross dannebrog", || nordic("Denmark", (37.0, 28.0), 0xc8102e, 14.0, &[(4.0, WHITE)])),
    ("flag_east_timor", "East Timor", "asia triangle star timor-leste", east_timor),
    ("flag_england", "England", "europe st george cross", england),
    ("flag_estonia", "Estonia", "europe tricolour baltic", || fess("Estonia", 11.0, 7.0, &[(1.0, 0x0072ce), (1.0, BLACK), (1.0, WHITE)])),
    ("flag_eu", "European Union", "europe twelve stars", european_union),
    ("flag_faroe", "Faroe Islands", "europe nordic cross", || nordic("Faroe Islands", (22.0, 16.0), WHITE, 8.0, &[(4.0, 0x0065bd), (2.0, 0xed2939)])),
    ("flag_finland", "Finland", "europe nordic cross", || nordic("Finland", (18.0, 11.0), WHITE, 6.5, &[(3.0, 0x002f6c)])),
    ("flag_france", "France", "europe tricolour", || pale("France", 3.0, 2.0, &[(1.0, 0x000091), (1.0, WHITE), (1.0, 0xe1000f)])),
    ("flag_gabon", "Gabon", "africa tricolour", || fess("Gabon", 4.0, 3.0, &[(1.0, 0x009e60), (1.0, 0xfcd116), (1.0, 0x3a75c4)])),
    ("flag_georgia", "Georgia", "europe caucasus five crosses jerusalem", georgia),
    ("flag_germany", "Germany", "europe tricolour", || fess("Germany", 5.0, 3.0, &[(1.0, BLACK), (1.0, 0xdd0000), (1.0, 0xffcc00)])),
    ("flag_ghana", "Ghana", "africa black star", ghana),
    ("flag_greece", "Greece", "europe stripes cross", greece),
    ("flag_guinea_bissau", "Guinea-Bissau", "africa star", guinea_bissau),
    ("flag_guyana", "Guyana", "america golden arrowhead triangle", guyana),
    ("flag_honduras", "Honduras", "america five stars", honduras),
    ("flag_hungary", "Hungary", "europe tricolour", || fess("Hungary", 2.0, 1.0, &[(1.0, 0xce2939), (1.0, WHITE), (1.0, 0x477050)])),
    ("flag_iceland", "Iceland", "europe nordic cross", || nordic("Iceland", (25.0, 18.0), 0x02529c, 9.0, &[(4.0, WHITE), (2.0, 0xdc1e35)])),
    ("flag_india", "India", "asia ashoka chakra wheel", india),
    ("flag_indonesia", "Indonesia", "asia bicolour", || fess("Indonesia", 3.0, 2.0, &[(1.0, 0xce1126), (1.0, WHITE)])),
    ("flag_ireland", "Ireland", "europe tricolour", || pale("Ireland", 2.0, 1.0, &[(1.0, 0x169b62), (1.0, WHITE), (1.0, 0xff883e)])),
    ("flag_israel", "Israel", "asia star of david", israel),
    ("flag_italy", "Italy", "europe tricolour", || pale("Italy", 3.0, 2.0, &[(1.0, 0x008c45), (1.0, 0xf4f9ff), (1.0, 0xcd212a)])),
    ("flag_ivory_coast", "Ivory Coast", "africa tricolour cote d'ivoire", || pale("Ivory Coast", 3.0, 2.0, &[(1.0, 0xff8200), (1.0, WHITE), (1.0, 0x009a44)])),
    ("flag_jamaica", "Jamaica", "america caribbean saltire", jamaica),
    ("flag_japan", "Japan", "asia sun disc hinomaru", japan),
    ("flag_jordan", "Jordan", "asia arab triangle star", jordan),
    ("flag_kuwait", "Kuwait", "asia arab gulf", kuwait),
    ("flag_kyrgyzstan", "Kyrgyzstan", "asia sun tunduk", kyrgyzstan),
    ("flag_laos", "Laos", "asia disc", laos),
    ("flag_latvia", "Latvia", "europe baltic", || fess("Latvia", 2.0, 1.0, &[(2.0, 0x9d2235), (1.0, WHITE), (2.0, 0x9d2235)])),
    ("flag_lebanon", "Lebanon", "asia cedar tree", lebanon),
    ("flag_liberia", "Liberia", "africa stripes lone star", liberia),
    ("flag_lithuania", "Lithuania", "europe tricolour baltic", || fess("Lithuania", 5.0, 3.0, &[(1.0, 0xffb81c), (1.0, 0x046a38), (1.0, 0xbe3a34)])),
    ("flag_luxembourg", "Luxembourg", "europe tricolour", || fess("Luxembourg", 5.0, 3.0, &[(1.0, 0xef3340), (1.0, WHITE), (1.0, 0x00a3e0)])),
    ("flag_madagascar", "Madagascar", "africa", madagascar),
    ("flag_malaysia", "Malaysia", "asia stripes crescent star", malaysia),
    ("flag_mauritius", "Mauritius", "africa four bands", || fess("Mauritius", 3.0, 2.0, &[(1.0, 0xea2839), (1.0, 0x1a206d), (1.0, 0xffd500), (1.0, 0x00a551)])),
    ("flag_micronesia", "Micronesia", "oceania four stars", micronesia),
    ("flag_monaco", "Monaco", "europe bicolour", || fess("Monaco", 5.0, 4.0, &[(1.0, 0xce1126), (1.0, WHITE)])),
    ("flag_morocco", "Morocco", "africa pentagram star seal of solomon", morocco),
    ("flag_myanmar", "Myanmar", "asia burma star", myanmar),
    ("flag_namibia", "Namibia", "africa sun diagonal", namibia),
    ("flag_nauru", "Nauru", "oceania star equator", nauru),
    ("flag_nepal", "Nepal", "asia double pennon sun moon", nepal),
    ("flag_netherlands", "Netherlands", "europe tricolour dutch holland", || fess("Netherlands", 3.0, 2.0, &[(1.0, 0xad1d25), (1.0, WHITE), (1.0, 0x1e4785)])),
    ("flag_new_zealand", "New Zealand", "oceania southern cross union jack", new_zealand),
    ("flag_nigeria", "Nigeria", "africa", || pale("Nigeria", 2.0, 1.0, &[(1.0, 0x008751), (1.0, WHITE), (1.0, 0x008751)])),
    ("flag_north_macedonia", "North Macedonia", "europe sun rays", north_macedonia),
    ("flag_norway", "Norway", "europe nordic cross", || nordic("Norway", (22.0, 16.0), 0xba0c2f, 8.0, &[(4.0, WHITE), (2.0, 0x00205b)])),
    ("flag_pakistan", "Pakistan", "asia crescent star", pakistan),
    ("flag_palau", "Palau", "oceania moon disc", palau),
    ("flag_palestine", "Palestine", "asia arab triangle", palestine),
    ("flag_panama", "Panama", "america stars quarters", panama),
    ("flag_peru", "Peru", "america", || pale("Peru", 3.0, 2.0, &[(1.0, 0xd91023), (1.0, WHITE), (1.0, 0xd91023)])),
    ("flag_philippines", "Philippines", "asia sun stars triangle", philippines),
    ("flag_poland", "Poland", "europe bicolour", || fess("Poland", 8.0, 5.0, &[(1.0, WHITE), (1.0, 0xdc143c)])),
    ("flag_puerto_rico", "Puerto Rico", "america caribbean lone star", puerto_rico),
    ("flag_qatar", "Qatar", "asia gulf serrated maroon", qatar),
    ("flag_romania", "Romania", "europe tricolour", || pale("Romania", 3.0, 2.0, &[(1.0, 0x002b7f), (1.0, 0xfcd116), (1.0, 0xce1126)])),
    ("flag_saint_lucia", "Saint Lucia", "america caribbean pitons triangle", saint_lucia),
    ("flag_saint_vincent", "Saint Vincent", "america caribbean diamonds grenadines", saint_vincent),
    ("flag_scotland", "Scotland", "europe st andrew saltire", || Cloth::new(5.0, 3.0, solid(0x005eb8)).saltire(0.6, hex(WHITE)).done("Scotland")),
    ("flag_senegal", "Senegal", "africa tricolour star", senegal),
    ("flag_seychelles", "Seychelles", "africa rays", seychelles),
    ("flag_singapore", "Singapore", "asia crescent stars", singapore),
    ("flag_somalia", "Somalia", "africa star", || Cloth::new(162.0, 108.0, solid(0x4189dd)).star(star5(26.0), (81.0, 54.0), 0.0, hex(WHITE)).done("Somalia")),
    ("flag_south_africa", "South Africa", "africa rainbow", south_africa),
    ("flag_south_korea", "South Korea", "asia taegeuk trigram", south_korea),
    ("flag_spain", "Spain", "europe", || fess("Spain", 3.0, 2.0, &[(1.0, 0xaa151b), (2.0, 0xf1bf00), (1.0, 0xaa151b)])),
    ("flag_suriname", "Suriname", "america star", suriname),
    ("flag_sweden", "Sweden", "europe nordic cross", || nordic("Sweden", (16.0, 10.0), 0x006aa7, 6.0, &[(2.0, 0xfecc02)])),
    ("flag_switzerland", "Switzerland", "europe square cross", switzerland),
    ("flag_taiwan", "Taiwan", "asia republic of china sun", taiwan),
    ("flag_tanzania", "Tanzania", "africa diagonal", tanzania),
    ("flag_thailand", "Thailand", "asia trairanga stripes", || fess("Thailand", 9.0, 6.0, &[(1.0, 0xa51931), (1.0, 0xf4f5f8), (2.0, 0x2d2a4a), (1.0, 0xf4f5f8), (1.0, 0xa51931)])),
    ("flag_trinidad", "Trinidad and Tobago", "america caribbean diagonal", trinidad),
    ("flag_tunisia", "Tunisia", "africa crescent star", tunisia),
    ("flag_turkey", "Turkey", "europe asia crescent star turkiye", turkey),
    ("flag_ukraine", "Ukraine", "europe bicolour", || fess("Ukraine", 3.0, 2.0, &[(1.0, 0x0057b7), (1.0, 0xffd700)])),
    ("flag_uae", "United Arab Emirates", "asia arab gulf uae", emirates),
    ("flag_uk", "United Kingdom", "europe union jack great britain british", || Cloth::new(60.0, 30.0, union_jack(0x012169)).done("United Kingdom")),
    ("flag_usa", "United States", "america stars stripes fifty usa old glory", united_states),
    ("flag_vietnam", "Vietnam", "asia star", || Cloth::new(30.0, 20.0, solid(0xda251d)).star(star5(6.0), (15.0, 10.0), 0.0, hex(0xffff00)).done("Vietnam")),
    ("flag_wales", "Wales", "europe dragon y ddraig goch", wales),
];

fn fess(name: &str, w: f64, h: f64, list: &[(f64, u32)]) -> Document {
    Cloth::new(w, h, fesses(list)).done(name)
}

fn pale(name: &str, w: f64, h: f64, list: &[(f64, u32)]) -> Document {
    Cloth::new(w, h, pales(list)).done(name)
}

/// Crosses of the given widths laid over each other.
fn nordic(name: &str, (w, h): (f64, f64), field: u32, x: f64, crosses: &[(f64, u32)]) -> Document {
    crosses.iter().fold(Cloth::new(w, h, solid(field)), |c, &(t, ink)| c.nordic(x, t, hex(ink))).done(name)
}

/// `n` equal stripes in turn.
fn striped(n: u32, a: u32, b: u32) -> Coat {
    Coat::striped("barry", n, vec![hex(a).into(), hex(b).into()])
}

// ---- Africa ----

fn algeria() -> Document {
    Cloth::new(900.0, 600.0, pales(&[(1.0, 0x006633), (1.0, WHITE)]))
        .poly(&crescent((450.0, 300.0), 150.0, (486.23, 300.0), 120.0), hex(0xd21034)).named("Decrescent")
        .star(star5(75.0), (510.7, 300.0), 90.0, hex(0xd21034))
        .done("Algeria")
}

fn botswana() -> Document {
    fess("Botswana", 3.0, 2.0, &[(9.0, 0x6da9d2), (1.0, WHITE), (4.0, BLACK), (1.0, WHITE), (9.0, 0x6da9d2)])
}

fn burundi() -> Document {
    let field = Coat::divided("per_saltire", vec![hex(0xc8102e).into(), hex(0x43b02a).into()]);
    let mut c = Cloth::new(100.0, 60.0, field).saltire(8.0, hex(WHITE)).disc((50.0, 30.0), 17.0, hex(WHITE));
    for (x, y) in [(50.0, 21.2), (57.62, 34.4), (42.38, 34.4)] {
        c = c
            .star(star(6, 3.95, 0.577), (x, y), 0.0, hex(0x43b02a))
            .star(star(6, 3.45, 0.577), (x, y), 0.0, hex(0xc8102e));
    }
    c.done("Burundi")
}

fn cameroon() -> Document {
    Cloth::new(9.0, 6.0, pales(&[(1.0, 0x007a5e), (1.0, 0xce1126), (1.0, 0xfcd116)]))
        .star(star5(0.797), (4.5, 3.0), 0.0, hex(0xfcd116))
        .done("Cameroon")
}

fn cape_verde() -> Document {
    let bands = [(300.0, 0x003893), (50.0, WHITE), (50.0, 0xcf2027), (50.0, WHITE), (150.0, 0x003893)];
    Cloth::new(1020.0, 600.0, fesses(&bands))
        .stars_round(star5(30.0), 10, (382.5, 375.0), 150.0, hex(0xf7d116))
        .done("Cape Verde")
}

fn comoros() -> Document {
    let bands = [(1.0, 0xffc61e), (1.0, WHITE), (1.0, 0xce1126), (1.0, 0x3a75c4)];
    let c = Cloth::new(500.0, 300.0, fesses(&bands))
        .triangle(250.0, hex(0x3d8e33))
        .poly(&crescent((85.0, 150.0), 67.5, (115.0, 150.0), 67.5), hex(WHITE)).named("Decrescent");
    (0..4).fold(c, |c, i| c.star(star5(12.5), (100.0, 101.69 + 32.21 * i as f64), 0.0, hex(WHITE))).done("Comoros")
}

fn congo() -> Document {
    Cloth::new(3.0, 2.0, solid(0xfbde4a))
        .poly(&[(0.0, 0.0), (2.0, 0.0), (0.0, 2.0)], hex(0x009543))
        .poly(&[(3.0, 0.0), (3.0, 2.0), (1.0, 2.0)], hex(0xdc241f))
        .done("Congo")
}

fn ghana() -> Document {
    Cloth::new(9.0, 6.0, fesses(&[(1.0, 0xce1126), (1.0, 0xfcd116), (1.0, 0x006b3f)]))
        .star(star5(1.1056), (4.5, 3.1056), 0.0, hex(BLACK))
        .done("Ghana")
}

fn guinea_bissau() -> Document {
    Cloth::new(12.0, 6.0, fesses(&[(1.0, 0xfcd116), (1.0, 0x009e49)]))
        .rect((0.0, 0.0), (4.0, 6.0), hex(0xce1126))
        .star(star5(1.0), (2.0, 3.0), 0.0, hex(BLACK))
        .done("Guinea-Bissau")
}

fn liberia() -> Document {
    Cloth::new(209.0, 110.0, striped(11, 0xbf0a30, WHITE))
        .inset((0.0, 0.0), (50.0, 50.0), Cloth::new(50.0, 50.0, solid(0x002868)).star(star5(15.0), (25.0, 26.0), 0.0, hex(WHITE)).coat())
        .done("Liberia")
}

fn madagascar() -> Document {
    Cloth::new(3.0, 2.0, fesses(&[(1.0, 0xfc3d32), (1.0, 0x007e3a)]))
        .rect((0.0, 0.0), (1.0, 2.0), hex(WHITE))
        .done("Madagascar")
}

fn morocco() -> Document {
    let tip = |i: i32| {
        let a = (144.0 * i as f64).to_radians();
        (450.0 + 127.0 * a.sin(), 300.0 - 127.0 * a.cos())
    };
    Cloth::new(900.0, 600.0, solid(0xc1272d))
        .stroke(&[0, 1, 2, 3, 4].map(tip), true, 14.3, hex(0x006233))
        .named("Pentagram interlaced")
        .done("Morocco")
}

fn namibia() -> Document {
    let field = Coat::divided("per_bend_sinister", vec![hex(0x003580).into(), hex(0x009543).into()]);
    Cloth::new(90.0, 60.0, field)
        .rising_band(20.0, hex(WHITE))
        .rising_band(15.0, hex(0xd21034))
        .star(star(12, 10.0, 0.6), (18.0, 16.34), 0.0, hex(0xffce00))
        .stroke(&arc((18.0, 16.34), 5.5, 0.0, 354.0), true, 1.0, hex(0x003580))
        .done("Namibia")
}

fn senegal() -> Document {
    Cloth::new(900.0, 600.0, pales(&[(1.0, 0x00853f), (1.0, 0xfdef42), (1.0, 0xe31b23)]))
        .star(star5(100.0), (450.0, 300.0), 0.0, hex(0x00853f))
        .done("Senegal")
}

fn seychelles() -> Document {
    // Five rays from the lower hoist, cut by the top edge and the fly.
    Cloth::new(6.0, 3.0, solid(WHITE))
        .poly(&[(0.0, 3.0), (0.0, 0.0), (2.0, 0.0)], hex(0x003d88))
        .poly(&[(0.0, 3.0), (2.0, 0.0), (4.0, 0.0)], hex(0xfcd955))
        .poly(&[(0.0, 3.0), (4.0, 0.0), (6.0, 0.0), (6.0, 1.0)], hex(0xd92223))
        .poly(&[(0.0, 3.0), (6.0, 2.0), (6.0, 3.0)], hex(0x007a39))
        .done("Seychelles")
}

fn south_africa() -> Document {
    Cloth::new(800.0, 534.0, fesses(&[(1.0, 0xe03c31), (1.0, 0x001489)]))
        .poly(&fork(0.0, 160.0, 426.0, 178.0), hex(WHITE))
        .poly(&fork(0.0, 97.0, 415.0, 213.0), hex(0x007749))
        .poly(&[(0.0, 65.0), (304.0, 267.0), (0.0, 469.0)], hex(0xffb81c))
        .poly(&[(0.0, 107.0), (240.0, 267.0), (0.0, 427.0)], hex(BLACK))
        .done("South Africa")
}

/// South Africa's lying Y between its corner width `a`, its throat `b` and the upper edge `y`.
fn fork(x: f64, a: f64, b: f64, y: f64) -> Vec<(f64, f64)> {
    let mirror = 534.0;
    vec![(x, 0.0), (a, 0.0), (b, y), (800.0, y), (800.0, mirror - y), (b, mirror - y), (a, mirror), (x, mirror)]
}

fn tanzania() -> Document {
    let field = Coat::divided("per_bend_sinister", vec![hex(0x1eb53a).into(), hex(0x00a3dd).into()]);
    Cloth::new(72.0, 48.0, field).rising_band(19.0, hex(0xfcd116)).rising_band(13.0, hex(BLACK)).done("Tanzania")
}

fn tunisia() -> Document {
    Cloth::new(120.0, 80.0, solid(0xe70013))
        .disc((60.0, 40.0), 20.0, hex(WHITE))
        .poly(&crescent((60.0, 40.0), 15.0, (64.0, 40.0), 12.0), hex(0xe70013)).named("Decrescent")
        .star(star5(9.0), (64.0, 40.0), -90.0, hex(0xe70013))
        .done("Tunisia")
}

// ---- America ----

fn argentina() -> Document {
    Cloth::new(800.0, 500.0, fesses(&[(1.0, 0x74acdf), (1.0, WHITE), (1.0, 0x74acdf)]))
        .charge("sun", (400.0, 250.0), 139.0, hex(0xf6b40e), |g| {
            g.params.points = Some(32);
            g.second = Some(hex(0xf6b40e));
        })
        .done("Argentina")
}

fn bahamas() -> Document {
    Cloth::new(6.0, 3.0, fesses(&[(1.0, 0x00778b), (1.0, 0xffc72c), (1.0, 0x00778b)]))
        .triangle(2.5981, hex(BLACK))
        .done("Bahamas")
}

fn brazil() -> Document {
    let c = (2100.0, 1470.0);
    let hub = (c.0 - 420.0, c.1 + 1470.0);
    let d = 420f64.hypot(1470.0);
    let lean = 420f64.atan2(1470.0).to_degrees();
    // Where a circle around the hub meets the edge of the blue disc, as an angle from the axis.
    let reach = |r: f64| ((d * d + r * r - 735.0 * 735.0) / (2.0 * d * r)).acos().to_degrees();
    let mut band = arc(hub, 1785.0, lean - reach(1785.0), lean + reach(1785.0));
    band.extend(arc(hub, 1680.0, lean + reach(1680.0), lean - reach(1680.0)));
    let cloth = Cloth::new(4200.0, 2940.0, solid(0x009b3a))
        .poly(&[(357.0, 1470.0), (2100.0, 357.0), (3843.0, 1470.0), (2100.0, 2583.0)], hex(0xfedf00))
        .disc(c, 735.0, hex(0x002776))
        .poly(&band, hex(WHITE))
        .text("ORDEM E PROGRESSO", hub, 72.0, hex(0x009b3a), |t| {
            t.font = "jost".into();
            t.path = "circle_top".into();
            t.bend = 1697.5 / 2940.0;
            t.transform.rotate = 14.2;
            t.tracking = 0.16;
        });
    let sizes = [31.5, 26.25, 21.0, 15.0, 10.5];
    SKY_OF_RIO
        .iter()
        .fold(cloth, |cloth, &(x, y, s)| cloth.star(star5(sizes[s - 1]), (c.0 + x, c.1 + y), 0.0, hex(WHITE)))
        .done("Brazil")
}

/// One star for every state: place from the centre of the disc and order of size.
const SKY_OF_RIO: [(f64, f64, usize); 27] = [
    (-600.0, -132.0, 1), (-535.0, 177.0, 1), (-625.0, 243.0, 2), (-463.0, 132.0, 4), (-382.0, 250.0, 2),
    (-404.0, 323.0, 3), (228.0, -228.0, 1), (515.0, 258.0, 1), (617.0, 265.0, 3), (545.0, 323.0, 2),
    (368.0, 477.0, 2), (367.0, 551.0, 3), (441.0, 419.0, 3), (500.0, 382.0, 2), (365.0, 405.0, 3),
    (-280.0, 30.0, 2), (200.0, -37.0, 3), (0.0, 330.0, 1), (85.0, 184.0, 2), (0.0, 118.0, 2),
    (-74.0, 184.0, 3), (-37.0, 235.0, 4), (220.0, 495.0, 2), (283.0, 430.0, 3), (162.0, 412.0, 3),
    (-295.0, 390.0, 1), (0.0, 575.0, 5),
];

fn canada() -> Document {
    Cloth::new(9600.0, 4800.0, pales(&[(1.0, 0xd80621), (2.0, WHITE), (1.0, 0xd80621)]))
        .charge("maple_leaf_canadian", (4800.0, 2415.0), 4030.0, hex(0xd80621), |_| ())
        .done("Canada")
}

fn chile() -> Document {
    Cloth::new(6.0, 4.0, fesses(&[(1.0, WHITE), (1.0, 0xda291c)]))
        .inset((0.0, 0.0), (2.0, 2.0), Cloth::new(2.0, 2.0, solid(0x0032a0)).star(star5(0.5), (1.0, 1.0), 0.0, hex(WHITE)).coat())
        .done("Chile")
}

fn cuba() -> Document {
    Cloth::new(30.0, 15.0, striped(5, 0x002a8f, WHITE))
        .triangle(12.99, hex(0xcb1515))
        .star(star5(2.5), (4.33, 7.5), 0.0, hex(WHITE))
        .done("Cuba")
}

fn guyana() -> Document {
    Cloth::new(1000.0, 600.0, solid(0x009e49))
        .triangle(1000.0, hex(WHITE))
        .poly(&[(0.0, 26.1), (912.0, 300.0), (0.0, 573.9)], hex(0xfcd116))
        .triangle(500.0, hex(BLACK))
        .poly(&[(0.0, 35.0), (441.7, 300.0), (0.0, 565.0)], hex(0xce1126))
        .done("Guyana")
}

fn honduras() -> Document {
    let c = Cloth::new(72.0, 36.0, fesses(&[(1.0, 0x00bce4), (1.0, WHITE), (1.0, 0x00bce4)]));
    let stars = [(26.0, 15.0), (46.0, 15.0), (36.0, 18.0), (26.0, 21.0), (46.0, 21.0)];
    stars.iter().fold(c, |c, &p| c.star(star5(2.0), p, 0.0, hex(0x00bce4))).done("Honduras")
}

fn jamaica() -> Document {
    let field = Coat::divided("per_saltire", vec![hex(0x007749).into(), hex(BLACK).into()]);
    Cloth::new(12.0, 6.0, field).saltire(1.0, hex(0xffb81c)).done("Jamaica")
}

fn panama() -> Document {
    let field = Coat::divided("quarterly", [WHITE, 0xda121a, 0x072357, WHITE].map(|c| hex(c).into()).to_vec());
    Cloth::new(12.0, 8.0, field)
        .star(star5(1.1056), (3.0, 2.1056), 0.0, hex(0x072357))
        .star(star5(1.1056), (9.0, 6.1056), 0.0, hex(0xda121a))
        .done("Panama")
}

fn puerto_rico() -> Document {
    Cloth::new(30.0, 20.0, striped(5, 0xef0000, WHITE))
        .triangle(17.32, hex(0x0a3161))
        .star(star5(3.75), (5.77, 10.0), 0.0, hex(WHITE))
        .done("Puerto Rico")
}

fn saint_lucia() -> Document {
    Cloth::new(12.0, 6.0, solid(0x66ccff))
        .poly(&[(6.0, 0.5279), (8.0, 5.4721), (4.0, 5.4721)], hex(WHITE))
        .poly(&[(6.0, 1.1946), (7.73, 5.4721), (4.27, 5.4721)], hex(BLACK))
        .poly(&[(6.0, 3.0), (8.0, 5.4721), (4.0, 5.4721)], hex(0xfcd116))
        .done("Saint Lucia")
}

fn saint_vincent() -> Document {
    let gem = |(x, y): (f64, f64)| [(x, y - 25.98), (x + 15.0, y), (x, y + 25.98), (x - 15.0, y)];
    let c = Cloth::new(240.0, 160.0, pales(&[(1.0, 0x002674), (2.0, 0xfcd022), (1.0, 0x007c2e)]));
    [(102.0, 77.94), (138.0, 77.94), (120.0, 109.12)]
        .iter()
        .fold(c, |c, &p| c.poly(&gem(p), hex(0x007c2e)))
        .done("Saint Vincent")
}

fn suriname() -> Document {
    Cloth::new(900.0, 600.0, fesses(&[(2.0, 0x377e3f), (1.0, WHITE), (4.0, 0xb40a2d), (1.0, WHITE), (2.0, 0x377e3f)]))
        .star(star5(120.0), (450.0, 311.46), 0.0, hex(0xecc81d))
        .done("Suriname")
}

fn trinidad() -> Document {
    Cloth::new(30.0, 18.0, solid(0xda1a35))
        .poly(&[(0.0, 0.0), (9.175, 0.0), (30.0, 18.0), (20.825, 18.0)], hex(WHITE))
        .poly(&[(1.529, 0.0), (7.646, 0.0), (28.471, 18.0), (22.354, 18.0)], hex(BLACK))
        .done("Trinidad and Tobago")
}

fn united_states() -> Document {
    let h = 7.0 / 13.0;
    let stars = Cloth::new(0.76, h, solid(0x0a3161)).star_field(star5(0.0308), 50, hex(WHITE)).coat();
    Cloth::new(1.9, 1.0, striped(13, 0xb31942, WHITE)).inset((0.0, 0.0), (0.76, h), stars).done("United States")
}

// ---- Asia ----

fn bahrain() -> Document {
    let mut edge = vec![(1500.0, 0.0), (375.0, 0.0)];
    for i in 0..5 {
        let y = 180.0 * i as f64;
        edge.extend([(600.0, y + 90.0), (375.0, y + 180.0)]);
    }
    edge.push((1500.0, 900.0));
    Cloth::new(1500.0, 900.0, solid(WHITE)).poly(&edge, hex(0xda291c)).done("Bahrain")
}

fn bangladesh() -> Document {
    Cloth::new(10.0, 6.0, solid(0x006a4e)).disc((4.5, 3.0), 2.0, hex(0xf42a41)).done("Bangladesh")
}

fn bhutan() -> Document {
    let field = Coat::divided("per_bend_sinister", vec![hex(0xffd520).into(), hex(0xff4e12).into()]);
    Cloth::new(900.0, 600.0, field)
        .charge("dragon_druk", (450.0, 300.0), 700.0, hex(WHITE), |_| ())
        .done("Bhutan")
}

fn china() -> Document {
    let c = Cloth::new(30.0, 20.0, solid(0xee1c25)).star(star5(3.0), (5.0, 5.0), 0.0, hex(0xffff00));
    // Each small star points at the large one.
    [((10.0, 2.0), 23.04), ((12.0, 4.0), 45.87), ((12.0, 7.0), 69.95), ((10.0, 9.0), 20.66)]
        .iter()
        .fold(c, |c, &(p, turn)| c.star(star5(1.0), p, turn, hex(0xffff00)))
        .done("China")
}

fn east_timor() -> Document {
    Cloth::new(36.0, 18.0, solid(0xda291c))
        .triangle(18.0, hex(0xffc72c))
        .triangle(12.0, hex(BLACK))
        .star(star5(3.0), (4.0, 9.0), -23.96, hex(WHITE))
        .done("East Timor")
}

fn india() -> Document {
    Cloth::new(900.0, 600.0, fesses(&[(1.0, 0xff671f), (1.0, WHITE), (1.0, 0x046a38)]))
        .charge("ashoka_chakra", (450.0, 300.0), 185.0, hex(0x06038d), |_| ())
        .done("India")
}

fn israel() -> Document {
    let up = [(550.0, 254.3), (676.2, 472.85), (423.8, 472.85)];
    let down = [(550.0, 545.7), (423.8, 327.15), (676.2, 327.15)];
    Cloth::new(1100.0, 800.0, solid(WHITE))
        .fess((75.0, 200.0), hex(0x0038b8))
        .fess((600.0, 725.0), hex(0x0038b8))
        .stroke(&up, true, 27.5, hex(0x0038b8))
        .stroke(&down, true, 27.5, hex(0x0038b8))
        .done("Israel")
}

fn japan() -> Document {
    Cloth::new(3.0, 2.0, solid(WHITE)).disc((1.5, 1.0), 0.6, hex(0xbc002d)).done("Japan")
}

fn jordan() -> Document {
    Cloth::new(28.0, 14.0, fesses(&[(1.0, BLACK), (1.0, WHITE), (1.0, 0x007a3d)]))
        .triangle(14.0, hex(0xce1126))
        .star(star(7, 1.0, 0.5), (4.325, 7.0), 0.0, hex(WHITE))
        .done("Jordan")
}

fn kuwait() -> Document {
    Cloth::new(12.0, 6.0, fesses(&[(1.0, 0x007a3d), (1.0, WHITE), (1.0, 0xce1126)]))
        .poly(&[(0.0, 0.0), (3.0, 2.0), (3.0, 4.0), (0.0, 6.0)], hex(BLACK))
        .done("Kuwait")
}

fn kyrgyzstan() -> Document {
    Cloth::new(5.0, 3.0, solid(0xe8112d))
        .charge("sun_tunduk", (2.5, 1.5), 1.8, hex(0xffef00), |g| g.second = Some(hex(0xe8112d)))
        .done("Kyrgyzstan")
}

fn laos() -> Document {
    Cloth::new(6.0, 4.0, fesses(&[(1.0, 0xce1126), (2.0, 0x002868), (1.0, 0xce1126)]))
        .disc((3.0, 2.0), 0.8, hex(WHITE))
        .done("Laos")
}

fn lebanon() -> Document {
    Cloth::new(6.0, 4.0, fesses(&[(1.0, 0xed1c24), (2.0, WHITE), (1.0, 0xed1c24)]))
        .charge("cedar", (3.0, 2.0), 2.0, hex(0x00a651), |_| ())
        .done("Lebanon")
}

fn malaysia() -> Document {
    let canton = Cloth::new(14.0, 8.0, solid(0x010066))
        .poly(&crescent((5.75, 4.0), 3.0, (6.42, 4.0), 2.667), hex(0xffcc00)).named("Decrescent")
        .star(star(14, 2.5, 0.4), (8.75, 4.0), 0.0, hex(0xffcc00))
        .coat();
    Cloth::new(28.0, 14.0, striped(14, 0xcc0001, WHITE)).inset((0.0, 0.0), (14.0, 8.0), canton).done("Malaysia")
}

fn myanmar() -> Document {
    Cloth::new(18.0, 12.0, fesses(&[(1.0, 0xfecb00), (1.0, 0x34b233), (1.0, 0xea2839)]))
        .star(star5(4.422), (9.0, 6.422), 0.0, hex(WHITE))
        .done("Myanmar")
}

fn nepal() -> Document {
    // The shape's box in units of a quarter of the hoist, and the corner the sheet measures from.
    let (w, h, x0, y0) = (3.5787, 4.3623, 0.1291, 0.2332);
    let sheet = |p: &(f64, f64)| ((p.0 + 15.0) / 20.0 + x0, p.1 / 20.0 + y0);
    let moon: Vec<_> = MOON.iter().map(sheet).collect();
    let mut d = Cloth::new(w, h, solid(0xdc143c))
        .poly(&moon, hex(WHITE))
        .star(star(12, 0.642, 0.634), sheet(&(0.0, 58.79)), 0.0, hex(WHITE))
        .with(Layer::ordinary("bordure", hex(0x003893)).ord(|o| o.size = 0.3007))
        .done("Nepal");
    d.shape = Shape::of("nepal");
    d
}

/// Nepal's crescent with its rays.
const MOON: [(f64, f64); 38] = [
    (0.0, 35.43), (3.78, 34.82), (7.06, 33.12), (9.64, 30.54), (11.34, 27.26), (11.95, 23.48), (11.23, 25.01),
    (10.32, 26.43), (9.22, 27.71), (7.97, 28.84), (6.58, 29.8), (5.56, 29.04), (7.56, 27.54), (5.14, 26.92),
    (6.42, 24.75), (3.92, 25.11), (4.29, 22.63), (2.12, 23.93), (1.5, 21.48), (0.0, 23.48), (-1.5, 21.48),
    (-2.12, 23.93), (-4.29, 22.63), (-3.92, 25.11), (-6.42, 24.75), (-5.14, 26.92), (-7.56, 27.54), (-5.56, 29.04),
    (-6.58, 29.8), (-7.97, 28.84), (-9.22, 27.71), (-10.32, 26.43), (-11.23, 25.01), (-11.95, 23.48),
    (-11.34, 27.26), (-9.64, 30.54), (-7.06, 33.12), (-3.78, 34.82),
];

fn pakistan() -> Document {
    Cloth::new(120.0, 80.0, pales(&[(1.0, WHITE), (3.0, 0x01411c)]))
        .poly(&crescent((75.0, 40.0), 24.0, (81.14, 34.55), 22.0), hex(WHITE)).named("Crescent")
        .star(star5(8.0), (86.96, 29.37), -23.63, hex(WHITE))
        .done("Pakistan")
}

fn palestine() -> Document {
    Cloth::new(6.0, 3.0, fesses(&[(1.0, BLACK), (1.0, WHITE), (1.0, 0x149954)]))
        .triangle(2.0, hex(0xe4312b))
        .done("Palestine")
}

fn philippines() -> Document {
    let hub = (28.0, 45.0);
    let turned = |deg: f64, (x, y): (f64, f64)| {
        let (s, c) = deg.to_radians().sin_cos();
        (hub.0 + x * c - y * s, hub.1 + x * s + y * c)
    };
    // Three beams for each of the eight provinces.
    let beams = [(-3.164, -15.909), (-2.219, -16.855), (0.0, 0.0), (-1.169, -17.831), (0.0, -19.0), (1.169, -17.831), (0.0, 0.0), (2.219, -16.855), (3.164, -15.909), (0.0, 0.0)];
    let rays: Vec<_> = (0..8).flat_map(|i| beams.map(|p| turned(45.0 * i as f64, p))).collect();
    let mut c = Cloth::new(180.0, 90.0, fesses(&[(1.0, 0x0038a8), (1.0, 0xce1126)]))
        .triangle(77.94, hex(WHITE))
        .poly(&rays, hex(0xfcd116))
        .disc(hub, 9.0, hex(0xfcd116));
    for turn in [0.0f64, 120.0, 240.0] {
        let a = turn.to_radians();
        c = c.star(star5(5.0), (25.98 + 37.96 * a.cos(), 45.0 + 37.96 * a.sin()), 90.0 + turn, hex(0xfcd116));
    }
    c.done("Philippines")
}

fn qatar() -> Document {
    let mut edge = vec![(28.0, 0.0), (8.213, 0.0)];
    for i in 0..9 {
        let y = 11.0 / 9.0 * i as f64;
        edge.extend([(10.453, y + 11.0 / 18.0), (8.213, y + 11.0 / 9.0)]);
    }
    edge.push((28.0, 11.0));
    Cloth::new(28.0, 11.0, solid(WHITE)).poly(&edge, hex(0x8a1538)).done("Qatar")
}

fn singapore() -> Document {
    Cloth::new(54.0, 36.0, fesses(&[(1.0, 0xef3340), (1.0, WHITE)]))
        .poly(&crescent((11.4, 9.0), 6.63, (14.4, 9.0), 6.63), hex(WHITE)).named("Decrescent")
        .stars_round(star5(1.725), 5, (15.03, 9.0), 3.8, hex(WHITE))
        .done("Singapore")
}

fn south_korea() -> Document {
    let c = Cloth::new(72.0, 48.0, solid(WHITE)).charge("taegeuk", (36.0, 24.0), 24.0, hex(0xcd2e3a), |g| {
        g.second = Some(hex(0x0047a0));
        g.transform.rotate = -90.0;
    });
    // Heaven, water, earth and fire: which of their bars, from the outside in, are broken.
    let slope = 56.31;
    [(-slope, [false, false, false]), (slope, [true, false, true]), (180.0 - slope, [true, true, true]), (180.0 + slope, [false, true, false])]
        .iter()
        .fold(c, |c, (turn, broken)| trigram(c, *turn, broken))
        .done("South Korea")
}

fn trigram(mut c: Cloth, turn: f64, broken: &[bool; 3]) -> Cloth {
    let (s, k) = turn.to_radians().sin_cos();
    let at = |(x, y): (f64, f64)| (36.0 + x * k - y * s, 24.0 + x * s + y * k);
    for (i, broken) in broken.iter().enumerate() {
        let y = -26.0 + 3.0 * i as f64;
        let spans: &[(f64, f64)] = if *broken { &[(-6.0, -0.5), (0.5, 6.0)] } else { &[(-6.0, 6.0)] };
        for &(a, b) in spans {
            c = c.poly(&[(a, y), (b, y), (b, y + 2.0), (a, y + 2.0)].map(at), hex(BLACK));
        }
    }
    c
}

fn taiwan() -> Document {
    let canton = Cloth::new(450.0, 300.0, solid(0x000095))
        .star(star(12, 112.5, 0.5176), (225.0, 150.0), 0.0, hex(WHITE))
        .disc((225.0, 150.0), 63.75, hex(0x000095))
        .disc((225.0, 150.0), 56.25, hex(WHITE))
        .coat();
    Cloth::new(900.0, 600.0, solid(0xfe0000)).inset((0.0, 0.0), (450.0, 300.0), canton).done("Taiwan")
}

fn turkey() -> Document {
    Cloth::new(90.0, 60.0, solid(0xe30a17))
        .poly(&crescent((30.0, 30.0), 15.0, (33.75, 30.0), 12.0), hex(WHITE)).named("Decrescent")
        .star(star5(7.5), (49.25, 30.0), -90.0, hex(WHITE))
        .done("Turkey")
}

fn emirates() -> Document {
    Cloth::new(12.0, 6.0, fesses(&[(1.0, 0x009639), (1.0, WHITE), (1.0, BLACK)]))
        .rect((0.0, 0.0), (3.0, 6.0), hex(0xef3340))
        .done("United Arab Emirates")
}

// ---- Europe ----

fn albania() -> Document {
    Cloth::new(7.0, 5.0, solid(0xda291c)).charge("eagle_skanderbeg", (3.5, 2.5), 3.3, hex(BLACK), |_| ()).done("Albania")
}

fn bosnia() -> Document {
    let c = Cloth::new(16.0, 8.0, solid(0x002395)).poly(&[(4.24, 0.0), (12.24, 0.0), (12.24, 8.0)], hex(0xfecb00));
    (0..9).map(|i| i as f64).fold(c, |c, i| c.star(star5(0.76), (2.8 + i, -0.09 + i), 0.0, hex(WHITE))).done("Bosnia and Herzegovina")
}

fn czechia() -> Document {
    Cloth::new(6.0, 4.0, fesses(&[(1.0, WHITE), (1.0, 0xd7141a)])).triangle(3.0, hex(0x11457e)).done("Czechia")
}

fn england() -> Document {
    Cloth::new(5.0, 3.0, solid(WHITE)).cross((2.5, 1.5), 0.6, hex(0xce1124)).done("England")
}

pub fn european_union() -> Document {
    Cloth::new(27.0, 18.0, solid(0x003399)).stars_round(star5(1.0), 12, (13.5, 9.0), 6.0, hex(0xffcc00)).done("European Union")
}

fn georgia() -> Document {
    let c = Cloth::new(30.0, 20.0, solid(WHITE)).cross((15.0, 10.0), 4.0, hex(0xda291c));
    [(6.5, 4.0), (23.5, 4.0), (6.5, 16.0), (23.5, 16.0)]
        .iter()
        .fold(c, |c, &p| c.poly(&bolnur(p), hex(0xda291c)))
        .done("Georgia")
}

/// A Bolnur-Katskhi cross: arms that widen in a slight curve.
fn bolnur((x, y): (f64, f64)) -> Vec<(f64, f64)> {
    let side = |t: f64| 0.5 + 0.2033 * (t / 2.046).powi(2);
    let arm: Vec<(f64, f64)> = [0.5, 1.0, 1.5, 2.046]
        .iter()
        .map(|&t| (-side(t), -t))
        .chain([(0.0, -2.092)])
        .chain([2.046, 1.5, 1.0].iter().map(|&t| (side(t), -t)))
        .collect();
    [0.0f64, 90.0, 180.0, 270.0]
        .iter()
        .flat_map(|deg| {
            let (s, c) = deg.to_radians().sin_cos();
            arm.iter().map(move |&(a, b)| (x + a * c - b * s, y + a * s + b * c)).collect::<Vec<_>>()
        })
        .collect()
}

fn greece() -> Document {
    let canton = Cloth::new(10.0, 10.0, solid(0x0d5eaf)).cross((5.0, 5.0), 2.0, hex(WHITE)).coat();
    Cloth::new(27.0, 18.0, striped(9, 0x0d5eaf, WHITE)).inset((0.0, 0.0), (10.0, 10.0), canton).done("Greece")
}

fn north_macedonia() -> Document {
    let (gold, red) = (0xf8e92e, 0xd82126);
    let mut c = Cloth::new(280.0, 140.0, solid(red));
    let rays: [[(f64, f64); 3]; 8] = [
        [(0.0, 84.0), (0.0, 56.0), (140.0, 70.0)],
        [(280.0, 84.0), (280.0, 56.0), (140.0, 70.0)],
        [(126.0, 0.0), (154.0, 0.0), (140.0, 55.0)],
        [(126.0, 140.0), (154.0, 140.0), (140.0, 85.0)],
        [(0.0, 0.0), (42.0, 0.0), (152.86, 77.72)],
        [(0.0, 140.0), (42.0, 140.0), (152.86, 62.28)],
        [(280.0, 0.0), (238.0, 0.0), (127.14, 77.72)],
        [(280.0, 140.0), (238.0, 140.0), (127.14, 62.28)],
    ];
    for r in rays {
        c = c.poly(&r, hex(gold));
    }
    c.disc((140.0, 70.0), 25.0, hex(red)).disc((140.0, 70.0), 20.0, hex(gold)).done("North Macedonia")
}

fn switzerland() -> Document {
    // A square of 32 with arms 6 wide and 7 long.
    let (o, a, b, z) = (6.0, 13.0, 19.0, 26.0);
    let cross = [(a, o), (b, o), (b, a), (z, a), (z, b), (b, b), (b, z), (a, z), (a, b), (o, b), (o, a), (a, a)];
    Cloth::new(32.0, 32.0, solid(0xda291c)).poly(&cross, hex(WHITE)).done("Switzerland")
}

/// Crosses of St Andrew, St Patrick and St George, on a field twice as long as high.
pub fn union_jack(blue: u32) -> Coat {
    Cloth::new(60.0, 30.0, solid(blue))
        .saltire(6.0, hex(WHITE))
        .with(Layer::ordinary("st_patrick_saltire", hex(0xc8102e)))
        .cross((30.0, 15.0), 10.0, hex(WHITE))
        .cross((30.0, 15.0), 6.0, hex(0xc8102e))
        .coat()
}

fn wales() -> Document {
    Cloth::new(5.0, 3.0, fesses(&[(1.0, WHITE), (1.0, 0x00ab39)]))
        .charge("dragon_welsh", (2.5, 1.5), 3.7, hex(0xd30731), |_| ())
        .done("Wales")
}

// ---- Oceania ----

fn australia() -> Document {
    let field = Cloth::new(10080.0, 5040.0, solid(0x00008b)).inset((0.0, 0.0), (5040.0, 2520.0), union_jack(0x00008b));
    [
        (star(7, 756.0, 4.0 / 9.0), (2520.0, 3780.0)),
        (star(7, 360.0, 4.0 / 9.0), (7560.0, 4200.0)),
        (star(7, 360.0, 4.0 / 9.0), (6300.0, 2205.0)),
        (star(7, 360.0, 4.0 / 9.0), (7560.0, 840.0)),
        (star(7, 360.0, 4.0 / 9.0), (8680.0, 1869.0)),
        (star(5, 210.0, 4.0 / 9.0), (8064.0, 2730.0)),
    ]
    .iter()
    .fold(field, |c, &(s, p)| c.star(s, p, 0.0, hex(WHITE)))
    .done("Australia")
}

fn micronesia() -> Document {
    Cloth::new(38.0, 20.0, solid(0x75b2dd))
        .stars_turned(star5(2.0), 4, (19.0, 10.0), 6.0, hex(WHITE))
        .done("Micronesia")
}

fn nauru() -> Document {
    Cloth::new(600.0, 300.0, solid(0x002b7f))
        .fess((137.5, 162.5), hex(0xffc61e))
        .star(star(12, 50.0, 0.533), (150.0, 212.5), 0.0, hex(WHITE))
        .done("Nauru")
}

fn new_zealand() -> Document {
    let mut c = Cloth::new(1200.0, 600.0, solid(0x012169)).inset((0.0, 0.0), (600.0, 300.0), union_jack(0x012169));
    // Bearings and distances around (900, 240) on the official sheet.
    for (p, white, red) in [((900.0, 120.0), 45.4, 30.0), ((1018.8, 223.3), 40.4, 25.0), ((761.4, 259.5), 45.4, 30.0), ((900.0, 480.0), 50.4, 35.0)] {
        c = c.star(star5(white), p, 0.0, hex(WHITE)).star(star5(red), p, 0.0, hex(0xc8102e));
    }
    c.done("New Zealand")
}

fn palau() -> Document {
    Cloth::new(800.0, 500.0, solid(0x0099ff)).disc((350.0, 250.0), 150.0, hex(0xffff00)).done("Palau")
}
