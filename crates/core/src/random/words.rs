//! Mottoes and names.

use super::themes::{Naming, Tongue};
use crate::util::Rng;

/// Motto, what it means, and the topics it suits.
type Line = (&'static str, &'static str, &'static str);

const LATIN: &[Line] = &[
    ("Fortis in arduis", "Strong in hardship", "war beast"),
    ("Fortiter et fideliter", "Bravely and faithfully", "war loyal"),
    ("Audentes fortuna iuvat", "Fortune favours the bold", "war sea"),
    ("Virtute et armis", "By courage and arms", "war"),
    ("Semper paratus", "Always ready", "war loyal"),
    ("Aut vincere aut mori", "Conquer or die", "war dark"),
    ("Nunquam retrorsum", "Never backwards", "war free"),
    ("Ense et animo", "With sword and spirit", "war"),
    ("Pugna pro patria", "Fight for your country", "war land"),
    ("Vincit qui patitur", "Who endures, conquers", "war hope"),
    ("Per ardua ad astra", "Through hardship to the stars", "star war"),
    ("Dum spiro pugno", "While I breathe, I fight", "war beast"),
    ("In utrumque paratus", "Ready for either", "war law"),
    ("Sine timore", "Without fear", "war beast"),
    ("Vi et animo", "By strength and courage", "war beast"),
    ("Ferro non gladio", "By iron, not by the sword", "craft peace"),
    ("Tenax propositi", "Firm of purpose", "war loyal"),
    ("Mox nox in rem", "Night is near: to business", "dark work"),
    ("Semper fidelis", "Always faithful", "loyal"),
    ("Fide et constantia", "By faith and steadfastness", "loyal faith"),
    ("Fidelis ad urnam", "True to the grave", "loyal dark"),
    ("In fide salus", "Safety in loyalty", "loyal faith"),
    ("Regi et patriae fidelis", "Faithful to king and country", "loyal crown"),
    ("Nec temere nec timide", "Neither rashly nor timidly", "loyal war law"),
    ("Constantia et virtute", "By constancy and courage", "loyal"),
    ("Una fides", "One faith kept", "loyal faith"),
    ("Pro rege et grege", "For king and people", "crown loyal"),
    ("Honor virtutis praemium", "Honour is the reward of virtue", "crown loyal"),
    ("Dieu et mon peuple", "God and my people", "crown faith"),
    ("Ich halte Wort", "I keep my word", "loyal city"),
    ("Noblesse oblige", "Rank has its duties", "crown"),
    ("Regnat qui servit", "He rules who serves", "crown law"),
    ("Corona virtutis merces", "A crown is the wage of virtue", "crown"),
    ("Firmitas in caelo", "Steadfastness in heaven", "crown star"),
    ("Lex et libertas", "Law and liberty", "law free city"),
    ("Fiat iustitia", "Let justice be done", "law"),
    ("Suum cuique", "To each his own", "law trade"),
    ("Aequitas super omnia", "Fairness above all", "law trade"),
    ("Iustitia et pax", "Justice and peace", "law peace"),
    ("Audi alteram partem", "Hear the other side", "law learn"),
    ("Concordia parvae res crescunt", "Small things grow by agreement", "city trade"),
    ("Salus populi suprema lex", "The people's welfare is the highest law", "law city"),
    ("Floreat civitas", "May the town flourish", "city flower"),
    ("Domus nostra portus", "Our house is a harbour", "city sea"),
    ("Portae patent", "The gates stand open", "city peace"),
    ("Unitas et labor", "Unity and work", "city work"),
    ("Turris fortissima virtus", "The strongest tower is virtue", "city war"),
    ("Muris et moribus", "By walls and by manners", "city law"),
    ("Libertas perpetua", "Liberty for ever", "free city"),
    ("Sub libertate quies", "Rest under freedom", "free peace"),
    ("Montani semper liberi", "Mountain people are always free", "free land"),
    ("Libertas in legibus", "Freedom within the laws", "free law"),
    ("Malo mori quam servire", "Rather death than slavery", "free war"),
    ("Aliis volat propriis", "She flies with her own wings", "free bird"),
    ("Liberi stamus", "We stand free", "free"),
    ("Patria cara carior libertas", "Dear is my country, dearer liberty", "free land"),
    ("Deus nobiscum", "God with us", "faith war"),
    ("In cruce spes", "Hope in the cross", "faith hope"),
    ("Lux in tenebris", "Light in darkness", "faith light dark"),
    ("Soli Deo gloria", "Glory to God alone", "faith"),
    ("Dominus providebit", "The Lord will provide", "faith land"),
    ("Pax intrantibus", "Peace to those who enter", "faith peace"),
    ("Ora et labora", "Pray and work", "faith work"),
    ("Cor unum", "One heart", "faith peace loyal"),
    ("Nisi Dominus frustra", "In vain without the Lord", "faith city"),
    ("Sub alis tuis", "Under your wings", "faith bird"),
    ("Crux mihi ancora", "The cross is my anchor", "faith sea"),
    ("Gratia et veritas", "Grace and truth", "faith learn"),
    ("Pax et bonum", "Peace and all good", "peace faith"),
    ("Pax quaeritur bello", "Peace is sought through war", "peace war"),
    ("Mitis sed fortis", "Gentle but strong", "peace beast flower"),
    ("Quies post laborem", "Rest after work", "peace work drink"),
    ("Candide et constanter", "Openly and steadily", "peace loyal"),
    ("Pax in terra nostra", "Peace in our land", "peace land"),
    ("Dum spiro spero", "While I breathe, I hope", "hope"),
    ("Post nubila Phoebus", "After clouds, the sun", "hope light sea"),
    ("Spes mea in caelis", "My hope is in heaven", "hope faith star"),
    ("Meliora sequor", "I follow better things", "hope learn"),
    ("Resurgam", "I shall rise again", "hope fire dark"),
    ("Cras melius", "Better tomorrow", "hope work"),
    ("Semper sursum", "Ever upwards", "hope star land"),
    ("Altiora peto", "I seek higher things", "hope star bird"),
    ("Per angusta ad augusta", "Through narrow ways to great ones", "hope learn"),
    ("Spes et fides", "Hope and faith", "hope faith"),
    ("Ab undis surgo", "I rise from the waves", "sea hope"),
    ("Mare nostrum domus", "The sea is our home", "sea"),
    ("Per mare per terras", "By sea and by land", "sea land war"),
    ("Ventis secundis", "With favourable winds", "sea trade"),
    ("Navigare necesse est", "To sail is necessary", "sea trade"),
    ("Tenet ancora fidem", "The anchor holds faith", "sea loyal"),
    ("Fluctuat nec mergitur", "Tossed but never sunk", "sea city"),
    ("In undis fortis", "Strong upon the waves", "sea war"),
    ("Immota triumphans", "Unmoved and triumphant", "sea war"),
    ("Tutus in undis", "Safe upon the waves", "sea"),
    ("Mari et silva", "By sea and forest", "sea tree"),
    ("Mare ditat", "The sea enriches", "sea trade flower"),
    ("Navem meam sequere", "Follow my ship", "sea dark"),
    ("Praeda omnibus", "Plunder for all", "sea dark trade"),
    ("Terra mater", "Mother earth", "land tree"),
    ("Ex terra copia", "Plenty from the earth", "land"),
    ("Montes et flumina", "Mountains and rivers", "land"),
    ("Fructus laboris", "The fruit of work", "land work drink"),
    ("Aratro et corde", "By plough and heart", "land work"),
    ("Ager alit", "The field feeds", "land"),
    ("Ut sementem feceris", "As you sow, so shall you reap", "land work"),
    ("Hic manebimus", "Here we shall stay", "land city"),
    ("E collibus fortitudo", "Strength from the hills", "land beast"),
    ("Flumen vitae", "The river of life", "land peace"),
    ("Sapere aude", "Dare to know", "learn"),
    ("Lux et veritas", "Light and truth", "learn light"),
    ("Scientia vincit tenebras", "Knowledge conquers darkness", "learn light dark"),
    ("Docendo discimus", "We learn by teaching", "learn"),
    ("Veritas vos liberabit", "The truth will set you free", "learn free"),
    ("Sapientia et doctrina", "Wisdom and learning", "learn"),
    ("Discere est vivere", "To learn is to live", "learn"),
    ("Nullius in verba", "Take nobody's word for it", "learn star"),
    ("Felix qui potuit causas", "Happy who knows the causes", "learn star"),
    ("Litteris servandis", "For the keeping of letters", "learn"),
    ("Doctrina lux mentis", "Learning is the light of the mind", "learn light"),
    ("Vox librorum", "The voice of books", "learn"),
    ("Quaere verum", "Seek the truth", "learn law"),
    ("Draco ne titilletur", "Let the dragon not be tickled", "learn dark"),
    ("Cave librum", "Beware of the book", "learn dark"),
    ("Mutatis mutandis", "With what must be changed, changed", "learn dark craft"),
    ("Numquam sine baculo", "Never without a staff", "learn star dark"),
    ("Fiat lux", "Let there be light", "light learn"),
    ("Luceo non uro", "I shine, not burn", "light fire"),
    ("Sol omnibus lucet", "The sun shines for everyone", "light hope"),
    ("Post tenebras lux", "After darkness, light", "light hope"),
    ("Lumen accipe et imperti", "Take the light and pass it on", "light learn"),
    ("Clarior ex ignibus", "Brighter from the flames", "light fire"),
    ("Ad astra", "To the stars", "star"),
    ("Sic itur ad astra", "Thus one goes to the stars", "star hope"),
    ("Astra inclinant", "The stars incline us", "star learn"),
    ("Inter stellas domus", "A home among the stars", "star"),
    ("Caelum non finis", "The sky is not the limit", "star"),
    ("Ultra lunam", "Beyond the moon", "star"),
    ("Stella duce", "Guided by a star", "star sea"),
    ("Silentium inter sidera", "Silence among the stars", "star dark"),
    ("Et in astris pax", "And in the stars, peace", "star peace tree"),
    ("Labor omnia vincit", "Work conquers all", "work"),
    ("Laborare est orare", "To work is to pray", "work faith"),
    ("Manu et mente", "With hand and mind", "craft learn work"),
    ("Arte et labore", "By skill and work", "craft work sport"),
    ("Ars longa", "Art endures", "craft learn"),
    ("Igne et malleo", "With fire and hammer", "craft fire"),
    ("Ex igne formosus", "Beautiful from the fire", "craft fire"),
    ("Mensura omnia", "Measure in all things", "craft trade law"),
    ("Opus artificem probat", "The work proves the maker", "craft"),
    ("Mente manuque", "By mind and hand", "craft"),
    ("Saxum non volutum", "The unrolled stone", "craft land"),
    ("Sub monte aurum", "Gold beneath the mountain", "craft trade land"),
    ("Fideliter facta manent", "Things made faithfully last", "craft loyal"),
    ("Pondere et numero", "By weight and number", "trade craft"),
    ("Bona fide", "In good faith", "trade loyal"),
    ("Mercatura et fide", "By trade and trust", "trade"),
    ("Pecunia non olet", "Money does not smell", "trade dark"),
    ("Omnia pretium habent", "Everything has a price", "trade dark"),
    ("Do ut des", "I give that you may give", "trade law"),
    ("In vino veritas", "In wine, truth", "drink"),
    ("Nunc est bibendum", "Now is the time to drink", "drink"),
    ("Vinum bonum laetificat", "Good wine gladdens", "drink"),
    ("Bibamus moriendum est", "Let us drink, for we must die", "drink dark"),
    ("Sol et vitis", "Sun and vine", "drink land"),
    ("Ex uva gaudium", "Joy from the grape", "drink land"),
    ("Hospes salve", "Welcome, guest", "drink peace city"),
    ("Memento mori", "Remember that you will die", "dark"),
    ("Mors ultima linea", "Death is the final line", "dark"),
    ("Umbra sumus", "We are shadow", "dark"),
    ("Mors mihi servit", "Death serves me", "dark"),
    ("Ossa non mentiuntur", "Bones do not lie", "dark learn"),
    ("Non omnis moriar", "Not all of me shall die", "dark hope"),
    ("Tempus fugit", "Time flies", "dark"),
    ("Nox aeterna", "Night without end", "dark"),
    ("Surgite mortui", "Rise, you dead", "dark"),
    ("Vigilo dum dormis", "I watch while you sleep", "dark bird beast"),
    ("Cave ursum", "Beware of the bear", "beast"),
    ("Leo non dormit", "The lion does not sleep", "beast war"),
    ("Aquila non captat muscas", "The eagle does not catch flies", "beast bird crown"),
    ("Cervus non servus", "A stag, not a servant", "beast free"),
    ("Lupus in silvis", "The wolf is in the woods", "beast tree"),
    ("Ungue leonem", "Know the lion by its claw", "beast"),
    ("Cornibus et corde", "With horns and heart", "beast"),
    ("Alis volo", "I fly on my own wings", "bird free"),
    ("Alta petit", "It seeks the heights", "bird star"),
    ("Cantu et volatu", "By song and flight", "bird peace"),
    ("Virescit vulnere virtus", "Courage grows green from a wound", "tree war"),
    ("Radicitus", "By the roots", "tree"),
    ("Quercus robur et salus", "The oak is strength and safety", "tree"),
    ("Crescit sub pondere", "It grows beneath the weight", "tree hope"),
    ("Tandem fit surculus arbor", "In time the shoot becomes a tree", "tree hope learn"),
    ("Silva custodit", "The forest keeps watch", "tree"),
    ("Folia cadunt radix manet", "Leaves fall, the root stays", "tree star"),
    ("Floret semper", "It is always in flower", "flower peace"),
    ("Dulcis inter spinas", "Sweet among thorns", "flower"),
    ("Vere novo", "In the new spring", "flower hope"),
    ("Suaviter sed fortiter", "Gently but firmly", "flower law"),
    ("Rosa sine spina", "A rose without a thorn", "flower"),
    ("Ex igne vita", "Life from the fire", "fire"),
    ("Ardens sed virens", "Burning but flourishing", "fire tree"),
    ("Igni et ferro", "By fire and iron", "fire war"),
    ("Altius citius", "Higher, faster", "sport"),
    ("Ludere ad vincendum", "Play to win", "sport"),
    ("Una vincimus", "Together we win", "sport loyal"),
    ("Mens sana in corpore sano", "A sound mind in a sound body", "sport learn"),
];

const ENGLISH: &[(&str, &str)] = &[
    ("Stand fast", "war loyal"),
    ("Strike true", "war craft"),
    ("First to answer", "war loyal"),
    ("No step back", "war free"),
    ("We hold the line", "war sport"),
    ("Hold fast", "sea loyal"),
    ("Touch not without cause", "beast war"),
    ("Dread and spare", "beast war"),
    ("Teeth before words", "beast war fire"),
    ("Blood pays for blood", "war dark"),
    ("Burn it down", "fire war dark"),
    ("Bones and glory", "dark war beast"),
    ("Hunt together", "beast sport"),
    ("Fear the claw", "beast sport"),
    ("Born to run", "sport beast"),
    ("One team, one town", "sport city"),
    ("Never beaten twice", "sport"),
    ("Play loud", "sport"),
    ("Always us", "sport loyal"),
    ("Till the final whistle", "sport"),
    ("Ever forward", "hope sport city"),
    ("Out of many hands, one work", "work craft city"),
    ("By hammer and hand", "craft work"),
    ("Measure twice", "craft"),
    ("Honest work, fair price", "trade craft"),
    ("Good measure", "trade drink"),
    ("Honest ale, warm hearth", "drink"),
    ("Last round, best round", "drink"),
    ("Rest, weary traveller", "drink peace"),
    ("Safe harbour", "sea city drink"),
    ("Hold to the tide", "sea"),
    ("The sea provides", "sea land"),
    ("Dead men tell no tales", "sea dark"),
    ("No prey, no pay", "sea dark trade"),
    ("Land, sea and liberty", "land sea free"),
    ("From the river to the hills", "land"),
    ("Our land, our care", "land tree"),
    ("Deep roots", "tree land"),
    ("Leave no trace", "tree land"),
    ("Rooted and rising", "tree hope"),
    ("Listen to the forest", "tree beast"),
    ("As the year turns", "tree peace land"),
    ("Bread and freedom", "free work"),
    ("The dawn is ours", "free fire hope"),
    ("Nothing without the people", "free work"),
    ("Freedom, peace and bread", "free peace work"),
    ("Many paths, one nation", "free land"),
    ("Light the way", "light hope learn"),
    ("Wonder first", "star learn"),
    ("Further", "star hope"),
    ("Toward every horizon", "star hope"),
    ("Quiet skies, long journeys", "star peace"),
    ("We know tomorrow", "star trade"),
    ("Your future, managed", "trade star dark"),
    ("Always watching", "dark trade"),
    ("Everything is for sale", "trade dark"),
    ("Do a good turn", "hope tree work"),
    ("Ready for the rain", "tree land work"),
    ("Still water", "peace flower"),
    ("The blossom returns", "flower peace"),
    ("Better together", "hope city sport"),
];

pub struct Motto {
    pub text: String,
    /// Translation, when it is not in English.
    pub meaning: Option<&'static str>,
}

/// A motto on one of the `topics`; ones that match several are likelier.
pub fn motto(rng: &mut Rng, topics: &[&str], tongue: Tongue) -> Motto {
    let english = match tongue {
        Tongue::Latin => false,
        Tongue::English => true,
        Tongue::Either => rng.chance(0.5),
    };
    let score = |tags: &str| {
        let hits = tags.split(' ').filter(|t| topics.contains(t)).count() as f64;
        hits * hits + 0.002
    };
    if english {
        let v: Vec<_> = ENGLISH.iter().map(|l| (score(l.1), l.0)).collect();
        return Motto { text: rng.weighted(&v).to_string(), meaning: None };
    }
    let v: Vec<_> = LATIN.iter().map(|l| (score(l.2), l)).collect();
    let l = rng.weighted(&v);
    Motto { text: l.0.into(), meaning: Some(l.1) }
}

/// Topics that suit a charge, by its group in the library.
pub fn topics(group: &str) -> &'static [&'static str] {
    match group {
        "Lions" => &["beast", "war", "crown"],
        "Beasts" | "Heads and limbs" | "Mythical" => &["beast", "war"],
        "Birds" => &["bird", "free"],
        "Sea life" | "Ships" => &["sea"],
        "Insects and reptiles" => &["work", "beast"],
        "People" => &["war", "loyal"],
        "Crosses" | "Faith" => &["faith"],
        "Stars and sky" | "Vehicles" => &["star", "light", "hope"],
        "Flowers" => &["flower", "peace"],
        "Trees and plants" => &["tree", "land"],
        "Land and weather" => &["land", "fire"],
        "Crowns and regalia" => &["crown", "law"],
        "Weapons" | "Armour" => &["war"],
        "Buildings" => &["city", "loyal"],
        "Tools" => &["craft", "work"],
        "Household" => &["craft", "trade", "drink"],
        "Music" => &["craft", "peace"],
        "Science" => &["learn", "star"],
        "Sport and games" => &["sport"],
        _ => &["loyal", "hope"],
    }
}

/// How a design is called, and what a round legend says.
#[derive(Clone, Debug, PartialEq)]
pub struct Name {
    pub full: String,
    pub top: String,
    pub bottom: String,
}

/// What names may refer to.
pub struct Subject<'a> {
    /// "lion", "stag's head"
    pub charge: &'a str,
    /// "red"
    pub colour: &'a str,
}

struct Pool {
    first: &'static str,
    second: &'static str,
    full: &'static [&'static str],
    top: &'static str,
    bottom: &'static [&'static str],
}

const HOUSES: &str = "Ashdown Blackwood Carrow Dunmore Everard Fairfax Greville Harcastle Ingram Kestrel Langley Mortain Norwood Oakeshott \
    Pembrey Ravenscar Selwyn Thorne Ulverston Vane Wolverhay Yarrow Aldermere Brackenbury Corvane Drummond Estwick Falconer Hawkmoor Lorimer";

const PLACES: &str = "Ash Black Brook Cold East Fair Green Haver Kings Lang Mar Nether North Oak Red Shel Stan Thorn West Whit Wood Wynd";

/// Name parts per theme. In the patterns, 1 and 2 are the parts, C the charge, K its colour and
/// Y a year; `1~2` joins without a space.
fn pool(n: Naming) -> Pool {
    let p = |first, second, full, top, bottom| Pool { first, second, full, top, bottom };
    match n {
        Naming::House => p(HOUSES, "", &["Arms of 1", "House 1", "1 of the K C"], "House 1", &["Arms and honour"]),
        Naming::Kingdom => p("Aurelia Borvania Carathia Dalmark Estria Galdor Hesperia Ilmaria Lothria Montferrand Navaria Ostmark Ruritania Sarland Valdora Vesperia", "",
            &["Royal arms of 1", "Crown of 1", "Kingdom of 1", "House of 1"], "Kingdom of 1", &["Royal arms", "By grace"]),
        Naming::County => p(PLACES, "shire ford combe mere bury wold dale marsh", &["1~2 County", "County of 1~2", "1~2"], "1~2", &["County council", "Borough"]),
        Naming::Clan => p("MacAllan MacBride MacCorrin MacDuff MacEwart MacInnes MacLaren MacNab MacRath MacTavish Buchan Cairns Dalziel Galbraith Kerrow Lochiel Ross Strathmore", "",
            &["Clan 1", "1 of the Glen", "Chief of Clan 1"], "Clan 1", &["Remember"]),
        Naming::German => p("Adlers Alten Brücken Eber Falken Hirsch Hohen Königs Linden Löwen Neu Rosen Schwarzen Stein Wolfs Winter", "burg stadt berg furt brück bach hafen feld",
            &["Freie Stadt 1~2", "Stadt 1~2", "Reichsstadt 1~2"], "Stadt 1~2", &["Freie Reichsstadt", "Anno Y"]),
        Naming::French => p("Saint-Aubin Saint-Clair Beaulieu Bellerive Chantemerle Clairvaux Fontenay Hauterive Lavaur Montclar Neuville Rochefort Tournelle Valmont Villefranche",
            "sur-Loire les-Vignes le-Château en-Forêt la-Rivière sur-Mer", &["1", "1-2", "Ville de 1"], "Ville de 1", &["Commune"]),
        Naming::Italian => p("Castel Monte Borgo Rocca San Torre Villa", "Fiorito Leone Vecchio Marino Aquila Rosso Sereno Franco Ulivo Drago",
            &["Comune di 1 2", "1 2", "Città di 1 2"], "Comune di 1 2", &["Città antica"]),
        Naming::Polish => p("Jastrzębiec Ostoja Korab Topór Zadora Nałęcz Pobóg Ślepowron Lubicz Dołęga Trzaska Gryf Rawicz Wieniawa", "", &["Herb 1", "1"], "Herb 1", &["Ród"]),
        Naming::Spanish => p("Alarcón Almazán Castellar Córdova Fuentes Guzmán Lerma Medina Montalbán Olivares Peñalver Santillana Valdés Villalobos", "",
            &["Casa de 1", "Armas de 1", "Reino de 1"], "Casa de 1", &["Armas"]),
        Naming::Nordic => p("Aske Bjørn Drake Fjord Hav Is Jarl Nord Ravn Skjold Storm Ulv", "havn land dal øy vik mark heim", &["1~2", "Flag of 1~2"], "1~2", &["Nord"]),
        Naming::Eastern => p("Saint+George Saint+Nicholas Saint+Demetrios The+Holy+Archangels Saint+Basil The+Transfiguration Saint+Helena The+Holy+Trinity Saint+Sava", "",
            &["Cathedral of 1", "Monastery of 1", "Eparchy of 1"], "1", &["Orthodox cathedral", "Monastery", "Light of the East"]),
        Naming::Mon => p("Aoki Fujita Hayashi Ishida Kawano Mori Nakamura Ogawa Sakura Takeda Ueda Yamane", "", &["Mon of the 1", "1 family mon"], "1", &["Mon"]),
        Naming::Nation => p("Alder Ariel Belmor Caldera Dovania Elaris Ferrania Gallia Isthmia Kaldora Lumeria Meridia Novara Orlanda Pelagia Solenne Tavria Verdania Zephyria", "",
            &["1", "Republic of 1", "Flag of 1"], "Republic of 1", &["Unity"]),
        Naming::Revolution => p("Free People's United First New", "Commune Republic Front Assembly Brigade Union League", &["1 2", "The 1 2", "Banner of the 1 2"], "1 2", &["Y"]),
        Naming::African => p("Azania Bakari Dahara Kasanda Lualaba Mandara Nyasa Ruvuma Songhara Tamasek Volta Zambara", "", &["Republic of 1", "1", "Union of 1"], "Republic of 1", &["Unity"]),
        Naming::Island => p("Coral Cormorant Halcyon Palm Pearl Saint+Brendan Saint+Lucy Turtle Trade+Wind Windward Leeward Lantern", "Islands Atoll Cays Isles",
            &["The 1 2", "1 2", "Flag of the 1 2"], "1 2", &["Y"]),
        Naming::Space => p("Aurora Borealis Daedalus Halley Horizon Kepler Meridian Odyssey Pathfinder Pioneer Polaris Selene Vega Voyager", "I II III IV V VII IX",
            &["1 2", "Mission 1 2", "1 Space Agency"], "1 2", &["Space agency", "Crew Y", "Deep space"]),
        Naming::Fleet => p("Antares Bellerophon Centauri Hyperion Intrepid Orion Resolute Sirius Valiant Vanguard Perseus Aldebaran", "Command Fleet Squadron Station Division",
            &["1 2", "1 2 insignia"], "1 2", &["Exploration", "Star fleet", "Year Y"]),
        Naming::Football => p("Ashford Blackmoor Castleton Dockside Eastgate Fairmile Harbour Ironbridge Kingsway Millbrook Northgate Oldham Parkside Redhill Riverside Southbank Weston", 
            "United City Rovers Athletic Wanderers Town Albion Rangers", &["1 2", "1 2 F.C."], "1 2", &["Football club", "Est. Y", "F.C. Y"]),
        Naming::University => p("Aldermere Ashcombe Bexhill Carrick Eastminster Fenwick Greyfriars Highgate Kingsbridge Northam Oakhurst Ravensworth Stonebridge Whitmore", "",
            &["University of 1", "1 College", "1 University"], "University of 1", &["Founded Y", "College"]),
        Naming::Military => p("Iron Night Desert Storm Thunder Ghost Steel Arctic Black Silent", "Wolves Hawks Vipers Lancers Guards Raiders Hammers Sentinels Riders",
            &["1 2", "No. N Squadron", "1 2 Squadron"], "1 2", &["No. N Squadron", "N Battalion", "N Wing"]),
        Naming::Naval => p("Ardent Bulwark Dauntless Endeavour Formidable Gallant Illustrious Kestrel Mermaid Nautilus Swift Tempest Triton Vigilant", "",
            &["Ship's badge, 1", "The 1", "Naval station 1"], "1", &["Naval service", "Est. Y"]),
        Naming::Guild => p("Bakers Brewers Carpenters Clockmakers Coopers Drapers Goldsmiths Masons Merchants Millers Saddlers Shipwrights Smiths Vintners Weavers", "",
            &["Guild of 1", "Company of 1", "Worshipful Company of 1"], "Guild of 1", &["Est. Y"]),
        Naming::Tavern => p("Old Merry Golden Thirsty Dancing Laughing Sleeping Crooked Proud Wandering", "", &["The K C", "The 1 C"], "=", &["Ales and beds", "Fine ales", "Est. Y", "Free house"]),
        Naming::Elven => p("Ael Caer Elen Gala Ith Lór Mith Nim Sil Thal", "dorei thiel wen ador lindë orin riel anor", &["House of 1~2", "1~2", "Court of 1~2"], "1~2", &["Under leaf and star"]),
        Naming::Dwarven => p("Khaz Bar Dur Grim Kar Mor Thrain Bal Nor", "ak-Dûm grund heim dal un-Gor hold rukh", &["Clan 1~2", "Halls of 1~2", "1~2"], "1~2", &["Under the mountain"]),
        Naming::Orcish => p("Grak Ur Mog Skar Gor Zug Nar Thrak", "nash gul bagh ruk dush mok", &["Warband of 1~2", "The 1~2", "1~2 Horde"], "1~2", &["Warband"]),
        Naming::Dark => p("Pale Hollow Silent Last Grey Sunken Nameless Bone", "Court Circle Vigil Crown Tomb Covenant Hour", &["The 1 2", "Order of the 1 2"], "The 1 2", &["Beyond the grave"]),
        Naming::Wizard => p("Astermoor Briarthorn Candlewick Dragonsgate Everdusk Foxglove Moonhollow Nightingale Owlsbridge Starfell Thistledown Wyrmwood", "",
            &["1 School of Magic", "1 Academy", "The 1 Collegium"], "1", &["School of magic"]),
        Naming::Pirate => p("Black Bloody Drowned Salty Mad Crimson One-Eyed Grim", "Gull Tide Revenge Fortune Widow Jack Kraken Mermaid", &["The 1 2", "Flag of the 1 2"], "The 1 2", &["No quarter"]),
        Naming::Druid => p("Nine+Stones Elder+Oak Old+Grove Moon+Well White+Hart Silver+Birch Long+Barrow Quiet+Water", "", &["Circle of the 1", "Keepers of the 1"], "1", &["Circle of the wood", "Keepers", "Solstice"]),
        Naming::Corporate => p("Arasei Helix Kuromatsu Lumen Nexus Omnidyne Sable Synthex Tessera Vantablack Zaibara Orbis", "Systems Dynamics Biotech Holdings Industries Neural Security",
            &["1 2", "1"], "1 2", &["Corp. Y", "Holdings", "Sector N"]),
        Naming::Sports => p("Bay+City Capital Coastal Granite Harbor Lake Metro Mountain North+Side River Summit Valley", "", &["1 {}", "The {}"], "{}", &["1", "Est. Y"]),
        Naming::Scout => p("Pine+Ridge Clear+Lake Eagle+Creek Fox+Hollow Bear+Mountain Silver+Falls Long+Trail Camp+Birch North+Woods", "", &["1", "Friends of 1"], "1", &["Camp Y", "Trail crew", "Explorer", "Summer camp"]),
        Naming::Wine => p("Beaumont Bellevue Corbières Fontanelle Haut-Clair La+Tour Les+Ormes Montrose Roquebrune Saint-Vivien Valcourt Vieux-Moulin", "",
            &["Château 1", "Domaine 1", "Clos 1"], "=", &["Grand vin", "Réserve", "Mis en bouteille au château", "Cuvée Y"]),
        Naming::Abbey => p("Saint+Alban Saint+Cuthbert Saint+Bride Our+Lady+of+the+Fields Saint+Osmund Holy+Cross Saint+Wilfrid Saint+Clare", "",
            &["Abbey of 1", "Priory of 1", "Bishopric of 1"], "1", &["Abbey", "Priory"]),
    }
}

fn part(rng: &mut Rng, list: &str) -> String {
    let v: Vec<&str> = list.split_whitespace().collect();
    if v.is_empty() { String::new() } else { rng.pick(&v).replace('+', " ") }
}

fn ordinal(n: usize) -> String {
    let end = match (n % 100, n % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{n}{end}")
}

pub fn name(rng: &mut Rng, naming: Naming, about: &Subject) -> Name {
    let p = pool(naming);
    let (first, second) = (part(rng, p.first), part(rng, p.second));
    let year = match naming {
        Naming::Space | Naming::Fleet | Naming::Corporate => 2030 + rng.below(160),
        Naming::Scout | Naming::Sports | Naming::Revolution => 1905 + rng.below(110),
        Naming::Football | Naming::Tavern | Naming::Naval => 1690 + rng.below(240),
        _ => 1180 + rng.below(700),
    };
    let number = 2 + rng.below(120);
    let full = *rng.pick(p.full);
    let bottom = *rng.pick(p.bottom);
    let mascot = plural(about.charge);
    let fill = |pattern: &str| {
        let words = pattern.split(' ').map(|w| match w {
            "1" => first.clone(),
            "2" => second.clone(),
            "1~2" => format!("{first}{second}"),
            "1-2" => format!("{first}-{second}"),
            "C" => title(about.charge),
            "K" => title(about.colour),
            "{}" => title(&mascot),
            "Y" => year.to_string(),
            "N" => if pattern.starts_with("No.") { number.to_string() } else { ordinal(number) },
            w => w.to_string(),
        });
        words.collect::<Vec<_>>().join(" ")
    };
    // "=" writes the full name on the design.
    Name { full: fill(full).replace(" of The ", " of the "), top: fill(if p.top == "=" { full } else { p.top }), bottom: fill(bottom) }
}

fn plural(s: &str) -> String {
    match s {
        "wolf" => "wolves".into(),
        "lightning" => "lightning".into(),
        "bison" => "bison".into(),
        "fox" => "foxes".into(),
        s if s.ends_with('s') => s.into(),
        s if s.ends_with("man") => format!("{}men", &s[..s.len() - 3]),
        s => format!("{s}s"),
    }
}

pub fn title(s: &str) -> String {
    s.split(' ')
        .map(|w| {
            // "Fleur de lis", "Cathedral of the Holy Trinity".
            if ["de", "of", "the", "lis"].contains(&w) {
                return w.to_string();
            }
            let mut c = w.chars();
            c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Everyday word for a charge: "lion", "stag", "ship".
pub fn plain_name(id: &str) -> String {
    const ODD: &[(&str, &str)] = &[
        ("lymphad", "ship"), ("caravel", "ship"), ("drakkar", "longship"), ("dragon_welsh", "dragon"), ("dragon_druk", "dragon"),
        ("talbot_sejant", "hound"), ("ram_profile", "ram"), ("beer_stein", "tankard"), ("flying_raven", "raven"), ("horse_head_couped", "stallion"),
        ("eagle_emblem", "eagle"), ("saber_toothed_cat_head", "sabretooth"), ("american_football_ball", "gridiron"), ("basketball_ball", "hoop"),
        ("volleyball_ball", "volley"), ("wolf_howl", "wolf"), ("wing_sword", "wing"), ("sun_in_glory", "sun"), ("spartan_helmet", "spartan"),
        ("viking_helmet", "viking"), ("rooster", "rooster"), ("hockey", "puck"), ("paw_print", "paw"),
    ];
    if let Some((_, n)) = ODD.iter().find(|o| o.0 == id) {
        return n.to_string();
    }
    const POSES: &[&str] = &[
        "rampant", "passant", "sejant", "statant", "courant", "salient", "lodged", "regardant", "reguardant", "guardant", "displayed", "erased",
        "caboshed", "couped", "head", "in", "glory", "pride", "with", "crossed", "flying", "2",
    ];
    let words: Vec<&str> = id.split('_').collect();
    let kept: Vec<&str> = words.iter().copied().filter(|w| !POSES.contains(w)).collect();
    if kept.is_empty() { words.join(" ") } else { kept.join(" ") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plenty_of_distinct_mottoes() {
        let mut all: Vec<&str> = LATIN.iter().map(|l| l.0).collect();
        assert!(all.len() >= 150, "{}", all.len());
        all.extend(ENGLISH.iter().map(|l| l.0));
        let n = all.len();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), n);
    }

    #[test]
    fn names_read_well() {
        let mut rng = Rng::new(3);
        let about = Subject { charge: "lion", colour: "red" };
        assert_eq!(plain_name("stag_head_caboshed"), "stag");
        assert_eq!(ordinal(112), "112th");
        assert_eq!(ordinal(22), "22nd");
        for _ in 0..40 {
            let n = name(&mut rng, Naming::Tavern, &about);
            assert!(n.full.contains("Lion"), "{}", n.full);
        }
    }
}
