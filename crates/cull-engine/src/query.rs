//! Natural-language search queries → English CLIP prompts.
//!
//! The CLIP text tower only understands English, while photographers type
//! "mariée bouquet" or "erster Tanz". A compact built-in glossary of the
//! vocabulary of weddings, events and portraits (French, Spanish, German,
//! Italian, Simplified Chinese, Russian), with colours, clothing and places,
//! translates the known words and phrases; unknown words (names, English
//! terms) pass through unchanged.
//! Matching ignores case and accents. Colours are also matched inflected
//! ("bleues", "rotes") and placed before their noun, as CLIP reads them best:
//! "haut rouge" and "rotes Kleid" become "red top" and "red dress". Chinese and
//! Japanese are typed without spaces, and Korean joins its particles to the
//! words: their known words are first set apart ([`segment`]).
//!
//! A multilingual text encoder aligned with CLIP would remove the need for
//! this glossary (v2); the glossary costs nothing and covers the frequent
//! queries.

/// Phrases first (longest match wins), then single words.
const GLOSSARY: &[(&str, &str)] = &[
    // ---- multi-word phrases -------------------------------------------
    ("premiere danse", "first dance"),
    ("ouverture de bal", "first dance"),
    ("coucher de soleil", "sunset"),
    ("lever de soleil", "sunrise"),
    ("piece montee", "wedding cake"),
    ("gateau de mariage", "wedding cake"),
    ("vin d honneur", "cocktail reception"),
    ("echange des alliances", "exchange of wedding rings"),
    ("photo de groupe", "group photo"),
    ("photos de groupe", "group photo"),
    ("seance couple", "couple portrait"),
    ("demoiselle d honneur", "bridesmaid"),
    ("demoiselles d honneur", "bridesmaids"),
    ("garcon d honneur", "groomsman"),
    ("noir et blanc", "black and white"),
    ("lancer de riz", "rice toss"),
    ("lancer du bouquet", "bouquet toss"),
    ("robe de mariee", "wedding dress"),
    ("noeud papillon", "bow tie"),
    ("lunettes de soleil", "sunglasses"),
    ("hotel de ville", "town hall"),
    ("mairie", "town hall"),
    ("primer baile", "first dance"),
    ("puesta de sol", "sunset"),
    ("tarta nupcial", "wedding cake"),
    ("blanco y negro", "black and white"),
    ("dama de honor", "bridesmaid"),
    ("vestido de novia", "wedding dress"),
    ("gafas de sol", "sunglasses"),
    ("erster tanz", "first dance"),
    ("sonnenuntergang", "sunset"),
    ("schwarz weiss", "black and white"),
    ("primo ballo", "first dance"),
    ("torta nuziale", "wedding cake"),
    ("bianco e nero", "black and white"),
    ("abito da sposa", "wedding dress"),
    ("occhiali da sole", "sunglasses"),
    ("tramonto", "sunset"),
    // Simplified Chinese is commonly typed without spaces, so frequent
    // compounds live beside their individual words.
    ("第一支舞", "first dance"),
    ("婚礼蛋糕", "wedding cake"),
    ("交换戒指", "exchange of wedding rings"),
    ("交换婚戒", "exchange of wedding rings"),
    ("集体照", "group photo"),
    ("合影", "group photo"),
    ("情侣肖像", "couple portrait"),
    ("情侣照", "couple portrait"),
    ("黑白照片", "black and white photo"),
    ("黑白", "black and white"),
    ("抛手捧花", "bouquet toss"),
    ("抛花球", "bouquet toss"),
    ("新娘礼服", "wedding dress"),
    ("婚纱", "wedding dress"),
    ("领结", "bow tie"),
    ("太阳镜", "sunglasses"),
    ("日落", "sunset"),
    ("夕阳", "sunset"),
    ("日出", "sunrise"),
    ("新娘手捧花", "bride holding a bouquet of flowers"),
    ("红色连衣裙", "red dress"),
    ("蓝色连衣裙", "blue dress"),
    ("白色连衣裙", "white dress"),
    ("红裙子", "red dress"),
    ("白裙子", "white dress"),
    ("蓝裙子", "blue dress"),
    ("黑裙子", "black dress"),
    ("男性", "man"),
    ("女性", "woman"),
    ("雨伞", "umbrella"),
    // ---- Simplified Chinese: people ----------------------------------
    ("新娘", "bride"),
    ("新郎", "groom"),
    ("新人", "bride and groom"),
    ("情侣", "couple"),
    ("儿童", "child"),
    ("孩子", "child"),
    ("婴儿", "baby"),
    ("宝宝", "baby"),
    ("家人", "family"),
    ("家庭", "family"),
    ("宾客", "guests"),
    ("父亲", "father"),
    ("母亲", "mother"),
    ("父母", "parents"),
    ("祖母", "grandmother"),
    ("祖父", "grandfather"),
    ("伴郎", "groomsman"),
    ("伴娘", "bridesmaid"),
    ("男人", "man"),
    ("女人", "woman"),
    ("女孩", "girl"),
    ("男孩", "boy"),
    ("朋友", "friends"),
    ("狗", "dog"),
    ("猫", "cat"),
    // ---- Simplified Chinese: things and clothing ---------------------
    ("手捧花", "bouquet of flowers"),
    ("花束", "bouquet of flowers"),
    ("鲜花", "flowers"),
    ("婚戒", "wedding ring"),
    ("戒指", "ring"),
    ("蛋糕", "cake"),
    ("香槟", "champagne"),
    ("蜡烛", "candles"),
    ("汽车", "car"),
    ("化妆", "makeup"),
    ("发型", "hairstyle"),
    ("装饰", "decoration"),
    ("连衣裙", "dress"),
    ("裙子", "dress"),
    ("头纱", "veil"),
    ("西装", "suit"),
    ("鞋", "shoes"),
    ("上衣", "top"),
    ("衬衫", "shirt"),
    ("夹克", "jacket"),
    ("外套", "coat"),
    ("裤子", "trousers"),
    ("帽子", "hat"),
    ("领带", "tie"),
    ("眼镜", "glasses"),
    // ---- Simplified Chinese: colours ---------------------------------
    ("红色", "red"),
    ("蓝色", "blue"),
    ("绿色", "green"),
    ("黄色", "yellow"),
    ("黑色", "black"),
    ("白色", "white"),
    ("粉色", "pink"),
    ("紫色", "purple"),
    ("橙色", "orange"),
    ("灰色", "gray"),
    ("棕色", "brown"),
    ("金色", "gold"),
    ("银色", "silver"),
    ("米色", "beige"),
    // ---- Simplified Chinese: places ----------------------------------
    ("教堂", "church"),
    ("海滩", "beach"),
    ("沙滩", "beach"),
    ("大海", "sea"),
    ("山", "mountain"),
    ("森林", "forest"),
    ("花园", "garden"),
    ("城堡", "castle"),
    ("大厅", "hall"),
    ("城市", "city"),
    ("街道", "street"),
    ("田野", "field"),
    ("公园", "park"),
    ("湖", "lake"),
    ("河流", "river"),
    ("舞台", "stage"),
    ("餐厅", "restaurant"),
    // ---- Simplified Chinese: moments, light and style ----------------
    ("仪式", "ceremony"),
    ("婚礼", "wedding"),
    ("舞蹈", "dancing"),
    ("跳舞", "dancing"),
    ("亲吻", "kiss"),
    ("接吻", "kiss"),
    ("拥抱", "hug"),
    ("微笑", "smiling"),
    ("大笑", "laughing"),
    ("哭泣", "crying"),
    ("眼泪", "tears"),
    ("演讲", "speech"),
    ("致辞", "speech"),
    ("敬酒", "toast"),
    ("晚宴", "dinner"),
    ("派对", "party"),
    ("准备", "getting ready"),
    ("肖像", "portrait"),
    ("夜晚", "night"),
    ("太阳", "sun"),
    ("雨", "rain"),
    ("雪", "snow"),
    ("逆光", "backlit"),
    ("剪影", "silhouette"),
    // ---- Russian --------------------------------------------------------
    ("букет невесты", "bridal bouquet"),
    ("первый танец", "first dance"),
    ("первый танец молодоженов", "first dance"),
    ("семья на закате", "family at sunset"),
    ("обмен кольцами", "exchange of wedding rings"),
    ("обручальные кольца", "wedding rings"),
    ("свадебное платье", "wedding dress"),
    ("белое платье", "white dress"),
    ("синее платье", "blue dress"),
    ("голубое платье", "light blue dress"),
    ("красное платье", "red dress"),
    ("черное платье", "black dress"),
    ("свадебный торт", "wedding cake"),
    ("групповой портрет", "group portrait"),
    ("групповое фото", "group photo"),
    ("групповой снимок", "group photo"),
    ("черно-белое фото", "black and white"),
    ("жених и невеста", "bride and groom"),
    ("невеста с букетом", "bride holding flowers"),
    ("невеста", "bride"),
    ("жених", "groom"),
    ("молодожены", "bride and groom"),
    ("семья", "family"),
    ("дети", "children"),
    ("гости", "guests"),
    ("собака", "dog"),
    ("церемония", "ceremony"),
    ("сборы", "getting ready"),
    ("фуршет", "cocktail reception"),
    ("букет", "bouquet of flowers"),
    ("цветы", "flowers"),
    ("платье", "dress"),
    ("портрет", "portrait"),
    ("поцелуй", "kiss"),
    ("улыбка", "smiling"),
    ("закат", "sunset"),
    ("рассвет", "sunrise"),
    ("дождь", "rain"),
    ("снег", "snow"),
    ("пляж", "beach"),
    ("черно-белый", "black and white"),
    ("черно-белая", "black and white"),
    ("черно-белые", "black and white"),
    ("день рождения", "birthday party"),
    ("закрытые глаза", "closed eyes"),
    ("бросок букета", "bouquet toss"),
    ("солнечные очки", "sunglasses"),
    ("невесты", "bride"),
    ("невесту", "bride"),
    ("невестой", "bride"),
    ("невесте", "bride"),
    ("жениха", "groom"),
    ("женихом", "groom"),
    ("жениху", "groom"),
    ("молодоженов", "bride and groom"),
    ("молодоженами", "bride and groom"),
    ("пара", "couple"),
    ("пары", "couple"),
    ("пару", "couple"),
    ("семьи", "family"),
    ("семью", "family"),
    ("семьей", "family"),
    ("детей", "children"),
    ("детьми", "children"),
    ("детям", "children"),
    ("ребенок", "child"),
    ("ребенка", "child"),
    ("ребенком", "child"),
    ("малыш", "baby"),
    ("младенец", "baby"),
    ("гостей", "guests"),
    ("гостями", "guests"),
    ("отец", "father"),
    ("папа", "father"),
    ("мама", "mother"),
    ("мать", "mother"),
    ("бабушка", "grandmother"),
    ("дедушка", "grandfather"),
    ("подружка", "bridesmaid"),
    ("мужчина", "man"),
    ("мужчины", "man"),
    ("женщина", "woman"),
    ("женщины", "woman"),
    ("девочка", "girl"),
    ("девушка", "girl"),
    ("мальчик", "boy"),
    ("друзья", "friends"),
    ("друзей", "friends"),
    ("собаки", "dog"),
    ("собаку", "dog"),
    ("собакой", "dog"),
    ("кошка", "cat"),
    ("кот", "cat"),
    ("свадьба", "wedding"),
    ("свадьбы", "wedding"),
    ("свадьбе", "wedding"),
    ("кольцо", "ring"),
    ("кольца", "rings"),
    ("торт", "cake"),
    ("торта", "cake"),
    ("тортом", "cake"),
    ("шампанское", "champagne"),
    ("свечи", "candles"),
    ("машина", "car"),
    ("автомобиль", "car"),
    ("макияж", "makeup"),
    ("фата", "veil"),
    ("фату", "veil"),
    ("фате", "veil"),
    ("фатой", "veil"),
    ("платья", "dress"),
    ("платьем", "dress"),
    ("костюм", "suit"),
    ("костюме", "suit"),
    ("туфли", "shoes"),
    ("обувь", "shoes"),
    ("рубашка", "shirt"),
    ("рубашке", "shirt"),
    ("куртка", "jacket"),
    ("пиджак", "jacket"),
    ("шляпа", "hat"),
    ("шляпе", "hat"),
    ("галстук", "tie"),
    ("бабочка", "bow tie"),
    ("очки", "glasses"),
    ("очках", "glasses"),
    ("церковь", "church"),
    ("церкви", "church"),
    ("храм", "church"),
    ("пляже", "beach"),
    ("море", "sea"),
    ("моря", "sea"),
    ("гора", "mountain"),
    ("горы", "mountain"),
    ("горах", "mountain"),
    ("лес", "forest"),
    ("лесу", "forest"),
    ("сад", "garden"),
    ("саду", "garden"),
    ("замок", "castle"),
    ("город", "city"),
    ("городе", "city"),
    ("улица", "street"),
    ("улице", "street"),
    ("поле", "field"),
    ("парк", "park"),
    ("парке", "park"),
    ("озеро", "lake"),
    ("озере", "lake"),
    ("река", "river"),
    ("сцена", "stage"),
    ("сцене", "stage"),
    ("ресторан", "restaurant"),
    ("ресторане", "restaurant"),
    ("танец", "dancing"),
    ("танцы", "dancing"),
    ("танцуют", "dancing"),
    ("объятия", "hug"),
    ("объятие", "hug"),
    ("обнимаются", "hug"),
    ("смех", "laughing"),
    ("смеются", "laughing"),
    ("улыбки", "smiling"),
    ("улыбкой", "smiling"),
    ("слезы", "tears"),
    ("речь", "speech"),
    ("тост", "toast"),
    ("ужин", "dinner"),
    ("вечеринка", "party"),
    ("ночь", "night"),
    ("ночью", "night"),
    ("закате", "sunset"),
    ("закатом", "sunset"),
    ("рассвете", "sunrise"),
    ("снегу", "snow"),
    ("снегом", "snow"),
    ("дождем", "rain"),
    ("солнце", "sun"),
    ("силуэт", "silhouette"),
    ("букетом", "bouquet of flowers"),
    ("букеты", "bouquet of flowers"),
    ("цветами", "flowers"),
    ("цветов", "flowers"),
    ("портреты", "portrait"),
    // Stems of the colours: their endings are in [`COLOUR_ENDINGS`].
    ("красн", "red"),
    ("син", "blue"),
    ("голуб", "blue"),
    ("зелен", "green"),
    ("желт", "yellow"),
    ("черн", "black"),
    ("бел", "white"),
    ("розов", "pink"),
    ("фиолетов", "purple"),
    ("оранжев", "orange"),
    ("сер", "gray"),
    ("коричнев", "brown"),
    ("золот", "gold"),
    ("серебрян", "silver"),
    ("бежев", "beige"),
    // ---- people ---------------------------------------------------------
    ("mariee", "bride"),
    ("marie", "groom"),
    ("maries", "bride and groom"),
    ("couple", "couple"),
    ("enfant", "child"),
    ("enfants", "children"),
    ("bebe", "baby"),
    ("famille", "family"),
    ("invites", "guests"),
    ("invite", "guest"),
    ("pere", "father"),
    ("mere", "mother"),
    ("parents", "parents"),
    ("grand-mere", "grandmother"),
    ("grand-pere", "grandfather"),
    ("temoin", "best man"),
    ("temoins", "witnesses"),
    ("pretre", "priest"),
    ("homme", "man"),
    ("femme", "woman"),
    ("fille", "girl"),
    ("garcon", "boy"),
    ("amis", "friends"),
    ("chien", "dog"),
    ("perro", "dog"),
    ("hund", "dog"),
    ("cane", "dog"),
    ("neonato", "baby"),
    ("novia", "bride"),
    ("novio", "groom"),
    ("novios", "bride and groom"),
    ("nino", "child"),
    ("ninos", "children"),
    ("familia", "family"),
    ("braut", "bride"),
    ("brautigam", "groom"),
    ("brautpaar", "bride and groom"),
    ("kind", "child"),
    ("kinder", "children"),
    ("familie", "family"),
    ("gaste", "guests"),
    ("sposa", "bride"),
    ("sposo", "groom"),
    ("sposi", "bride and groom"),
    ("bambino", "child"),
    ("bambini", "children"),
    ("famiglia", "family"),
    ("ospiti", "guests"),
    // ---- things ---------------------------------------------------------
    ("bouquet", "bouquet of flowers"),
    ("fleurs", "flowers"),
    ("fleur", "flower"),
    ("alliance", "wedding ring"),
    ("alliances", "wedding rings"),
    ("bague", "ring"),
    ("bagues", "rings"),
    ("gateau", "cake"),
    ("champagne", "champagne"),
    ("verre", "glass"),
    ("verres", "glasses"),
    ("table", "table"),
    ("voiture", "car"),
    ("maquillage", "makeup"),
    ("coiffure", "hairstyle"),
    ("decoration", "decoration"),
    ("bougies", "candles"),
    ("bougie", "candle"),
    ("ramo", "bouquet of flowers"),
    ("flores", "flowers"),
    ("anillos", "rings"),
    ("anillo", "ring"),
    ("tarta", "cake"),
    ("coche", "car"),
    ("brautstrauss", "bridal bouquet"),
    ("blumen", "flowers"),
    ("ringe", "rings"),
    ("ring", "ring"),
    ("torte", "cake"),
    ("kuchen", "cake"),
    ("auto", "car"),
    ("fiori", "flowers"),
    ("anelli", "rings"),
    ("anello", "ring"),
    ("torta", "cake"),
    ("macchina", "car"),
    // ---- clothing -------------------------------------------------------
    ("robe", "dress"),
    ("voile", "veil"),
    ("costume", "suit"),
    ("chaussures", "shoes"),
    ("chaussure", "shoe"),
    ("haut", "top"),
    ("chemise", "shirt"),
    ("tee-shirt", "t-shirt"),
    ("veste", "jacket"),
    ("manteau", "coat"),
    ("pantalon", "trousers"),
    ("jupe", "skirt"),
    ("chapeau", "hat"),
    ("cravate", "tie"),
    ("lunettes", "glasses"),
    ("vestido", "dress"),
    ("camisa", "shirt"),
    ("camiseta", "t-shirt"),
    ("chaqueta", "jacket"),
    ("abrigo", "coat"),
    ("pantalones", "trousers"),
    ("falda", "skirt"),
    ("sombrero", "hat"),
    ("corbata", "tie"),
    ("pajarita", "bow tie"),
    ("gafas", "glasses"),
    ("velo", "veil"),
    ("zapatos", "shoes"),
    ("traje", "suit"),
    ("kleid", "dress"),
    ("brautkleid", "wedding dress"),
    ("oberteil", "top"),
    ("hemd", "shirt"),
    ("jacke", "jacket"),
    ("mantel", "coat"),
    ("hose", "trousers"),
    ("hut", "hat"),
    ("krawatte", "tie"),
    ("fliege", "bow tie"),
    ("brille", "glasses"),
    ("sonnenbrille", "sunglasses"),
    ("schleier", "veil"),
    ("schuhe", "shoes"),
    ("anzug", "suit"),
    ("abito", "dress"),
    ("vestito", "dress"),
    ("camicia", "shirt"),
    ("maglietta", "t-shirt"),
    ("giacca", "jacket"),
    ("cappotto", "coat"),
    ("pantaloni", "trousers"),
    ("gonna", "skirt"),
    ("cappello", "hat"),
    ("cravatta", "tie"),
    ("farfallino", "bow tie"),
    ("occhiali", "glasses"),
    ("scarpe", "shoes"),
    // ---- colours (also inflected, see `inflected_colour`) ---------------
    ("rouge", "red"),
    ("bleu", "blue"),
    ("vert", "green"),
    ("jaune", "yellow"),
    ("noir", "black"),
    ("blanc", "white"),
    ("blanche", "white"),
    ("violet", "purple"),
    ("violette", "purple"),
    ("gris", "gray"),
    ("marron", "brown"),
    ("brun", "brown"),
    ("dore", "gold"),
    ("argent", "silver"),
    ("argente", "silver"),
    ("rojo", "red"),
    ("roja", "red"),
    ("azul", "blue"),
    ("verde", "green"),
    ("amarillo", "yellow"),
    ("amarilla", "yellow"),
    ("negro", "black"),
    ("negra", "black"),
    ("blanco", "white"),
    ("blanca", "white"),
    ("rosa", "pink"),
    ("morado", "purple"),
    ("morada", "purple"),
    ("lila", "purple"),
    ("naranja", "orange"),
    ("dorado", "gold"),
    ("dorada", "gold"),
    ("plateado", "silver"),
    ("plateada", "silver"),
    ("rot", "red"),
    ("blau", "blue"),
    ("grun", "green"),
    ("gelb", "yellow"),
    ("schwarz", "black"),
    ("weiss", "white"),
    ("grau", "gray"),
    ("braun", "brown"),
    ("silber", "silver"),
    ("silbern", "silver"),
    ("rosso", "red"),
    ("rossa", "red"),
    ("blu", "blue"),
    ("azzurro", "blue"),
    ("azzurra", "blue"),
    ("giallo", "yellow"),
    ("gialla", "yellow"),
    ("nero", "black"),
    ("nera", "black"),
    ("bianco", "white"),
    ("bianca", "white"),
    ("viola", "purple"),
    ("arancione", "orange"),
    ("grigio", "gray"),
    ("grigia", "gray"),
    ("marrone", "brown"),
    ("oro", "gold"),
    ("argento", "silver"),
    // ---- places ---------------------------------------------------------
    ("eglise", "church"),
    ("plage", "beach"),
    ("mer", "sea"),
    ("montagne", "mountain"),
    ("foret", "forest"),
    ("jardin", "garden"),
    ("chateau", "castle"),
    ("salle", "hall"),
    ("ville", "city"),
    ("rue", "street"),
    ("champ", "field"),
    ("montagnes", "mountains"),
    ("parc", "park"),
    ("lac", "lake"),
    ("riviere", "river"),
    ("chapelle", "chapel"),
    ("scene", "stage"),
    ("iglesia", "church"),
    ("capilla", "chapel"),
    ("ayuntamiento", "town hall"),
    ("municipio", "town hall"),
    ("playa", "beach"),
    ("mar", "sea"),
    ("montana", "mountain"),
    ("bosque", "forest"),
    ("castillo", "castle"),
    ("parque", "park"),
    ("lago", "lake"),
    ("rio", "river"),
    ("calle", "street"),
    ("ciudad", "city"),
    ("campo", "field"),
    ("restaurante", "restaurant"),
    ("escenario", "stage"),
    ("kirche", "church"),
    ("kapelle", "chapel"),
    ("rathaus", "town hall"),
    ("standesamt", "town hall"),
    ("strand", "beach"),
    ("meer", "sea"),
    ("berg", "mountain"),
    ("berge", "mountains"),
    ("wald", "forest"),
    ("garten", "garden"),
    ("schloss", "castle"),
    ("burg", "castle"),
    ("see", "lake"),
    ("fluss", "river"),
    ("strasse", "street"),
    ("stadt", "city"),
    ("feld", "field"),
    ("buhne", "stage"),
    ("chiesa", "church"),
    ("cappella", "chapel"),
    ("spiaggia", "beach"),
    ("mare", "sea"),
    ("montagna", "mountain"),
    ("bosco", "forest"),
    ("giardino", "garden"),
    ("parco", "park"),
    ("castello", "castle"),
    ("fiume", "river"),
    ("strada", "street"),
    ("citta", "city"),
    ("ristorante", "restaurant"),
    ("palco", "stage"),
    // ---- moments & actions ------------------------------------------------
    ("ceremonie", "ceremony"),
    ("cortege", "wedding procession"),
    ("danse", "dancing"),
    ("danser", "dancing"),
    ("bisou", "kiss"),
    ("baiser", "kiss"),
    ("rire", "laughing"),
    ("rires", "laughing"),
    ("sourire", "smiling"),
    ("calin", "hug"),
    ("etreinte", "hug"),
    ("pleurs", "crying"),
    ("larmes", "tears"),
    ("emotion", "emotional moment"),
    ("discours", "speech"),
    ("toast", "toast"),
    ("repas", "dinner"),
    ("diner", "dinner"),
    ("soiree", "party"),
    ("fete", "party"),
    ("preparatifs", "getting ready"),
    ("habillage", "getting dressed"),
    ("portrait", "portrait"),
    ("groupe", "group of people"),
    ("ceremonia", "ceremony"),
    ("baile", "dancing"),
    ("beso", "kiss"),
    ("abrazo", "hug"),
    ("sonrisa", "smiling"),
    ("risa", "laughing"),
    ("trauung", "wedding ceremony"),
    ("tanz", "dancing"),
    ("kuss", "kiss"),
    ("umarmung", "hug"),
    ("lacheln", "smiling"),
    ("lachen", "laughing"),
    ("rede", "speech"),
    ("cerimonia", "ceremony"),
    ("ballo", "dancing"),
    ("bacio", "kiss"),
    ("abbraccio", "hug"),
    ("sorriso", "smiling"),
    ("risata", "laughing"),
    // ---- light & style ----------------------------------------------------
    ("nuit", "night"),
    ("soleil", "sun"),
    ("pluie", "rain"),
    ("neige", "snow"),
    ("contre-jour", "backlit"),
    ("silhouette", "silhouette"),
    ("noche", "night"),
    ("atardecer", "sunset"),
    ("nieve", "snow"),
    ("nacht", "night"),
    ("schnee", "snow"),
    ("notte", "night"),
    ("neve", "snow"),
    // ---- Japanese ----------------------------------------------------------
    ("新郎新婦", "bride and groom"),
    ("花嫁", "bride"),
    ("新婦", "bride"),
    ("花婿", "groom"),
    ("カップル", "couple"),
    ("夫婦", "couple"),
    ("子供", "child"),
    ("子ども", "child"),
    ("こども", "child"),
    ("赤ちゃん", "baby"),
    ("家族", "family"),
    ("両親", "parents"),
    ("父", "father"),
    ("母", "mother"),
    ("お父さん", "father"),
    ("お母さん", "mother"),
    ("おばあちゃん", "grandmother"),
    ("おじいちゃん", "grandfather"),
    ("ゲスト", "guests"),
    ("参列者", "guests"),
    ("友人", "friends"),
    ("友達", "friends"),
    ("男の子", "boy"),
    ("女の子", "girl"),
    ("犬", "dog"),
    ("ブーケ", "bouquet of flowers"),
    ("ブーケトス", "bouquet toss"),
    ("花", "flowers"),
    ("指輪", "ring"),
    ("結婚指輪", "wedding rings"),
    ("指輪交換", "exchange of wedding rings"),
    ("指輪の交換", "exchange of wedding rings"),
    ("ケーキ", "cake"),
    ("ウェディングケーキ", "wedding cake"),
    ("ケーキ入刀", "wedding cake cutting"),
    ("シャンパン", "champagne"),
    ("キャンドル", "candles"),
    ("車", "car"),
    ("メイク", "makeup"),
    ("ヘアメイク", "hair and makeup"),
    ("装飾", "decoration"),
    ("ドレス", "dress"),
    ("ワンピース", "dress"),
    ("ウェディングドレス", "wedding dress"),
    ("ウエディングドレス", "wedding dress"),
    ("着物", "kimono"),
    ("和装", "kimono"),
    ("白無垢", "white wedding kimono"),
    ("振袖", "kimono"),
    ("袴", "hakama"),
    ("ベール", "veil"),
    ("スーツ", "suit"),
    ("タキシード", "tuxedo"),
    ("シャツ", "shirt"),
    ("ジャケット", "jacket"),
    ("コート", "coat"),
    ("ズボン", "trousers"),
    ("スカート", "skirt"),
    ("靴", "shoes"),
    ("ネクタイ", "tie"),
    ("蝶ネクタイ", "bow tie"),
    ("眼鏡", "glasses"),
    ("メガネ", "glasses"),
    ("サングラス", "sunglasses"),
    ("傘", "umbrella"),
    ("赤", "red"),
    ("赤い", "red"),
    ("赤色", "red"),
    ("青", "blue"),
    ("青い", "blue"),
    ("青色", "blue"),
    ("緑", "green"),
    ("緑色", "green"),
    ("黄色い", "yellow"),
    ("黒", "black"),
    ("黒い", "black"),
    ("黒色", "black"),
    ("白", "white"),
    ("白い", "white"),
    ("ピンク", "pink"),
    ("ピンク色", "pink"),
    ("紫", "purple"),
    ("オレンジ", "orange"),
    ("オレンジ色", "orange"),
    ("グレー", "gray"),
    ("茶色", "brown"),
    ("茶色い", "brown"),
    ("ゴールド", "gold"),
    ("銀色", "silver"),
    ("シルバー", "silver"),
    ("ベージュ", "beige"),
    ("教会", "church"),
    ("チャペル", "chapel"),
    ("神社", "shinto shrine"),
    ("海", "sea"),
    ("海岸", "beach"),
    ("海辺", "beach"),
    ("浜辺", "beach"),
    ("ビーチ", "beach"),
    ("森", "forest"),
    ("庭", "garden"),
    ("庭園", "garden"),
    ("城", "castle"),
    ("お城", "castle"),
    ("街", "city"),
    ("都市", "city"),
    ("道", "street"),
    ("公園", "park"),
    ("川", "river"),
    ("ステージ", "stage"),
    ("レストラン", "restaurant"),
    ("挙式", "ceremony"),
    ("結婚式", "wedding"),
    ("披露宴", "wedding reception"),
    ("ファーストダンス", "first dance"),
    ("ダンス", "dancing"),
    ("キス", "kiss"),
    ("ハグ", "hug"),
    ("抱擁", "hug"),
    ("笑顔", "smiling"),
    ("涙", "tears"),
    ("スピーチ", "speech"),
    ("乾杯", "toast"),
    ("ディナー", "dinner"),
    ("パーティー", "party"),
    ("支度", "getting ready"),
    ("お支度", "getting ready"),
    ("ポートレート", "portrait"),
    ("集合写真", "group photo"),
    ("白黒", "black and white"),
    ("モノクロ", "black and white"),
    ("誕生日", "birthday party"),
    ("夕日", "sunset"),
    ("夕焼け", "sunset"),
    ("夕暮れ", "sunset"),
    ("日の出", "sunrise"),
    ("朝日", "sunrise"),
    ("太陽", "sun"),
    ("夜", "night"),
    ("シルエット", "silhouette"),
    // ---- Korean ------------------------------------------------------------
    ("신부", "bride"),
    ("신랑", "groom"),
    ("신랑 신부", "bride and groom"),
    ("신랑신부", "bride and groom"),
    ("신부님", "priest"),
    ("커플", "couple"),
    ("부부", "couple"),
    ("아이", "child"),
    ("아이들", "children"),
    ("어린이", "child"),
    ("아기", "baby"),
    ("가족", "family"),
    ("하객", "guests"),
    ("손님", "guests"),
    ("아버지", "father"),
    ("아빠", "father"),
    ("어머니", "mother"),
    ("엄마", "mother"),
    ("부모님", "parents"),
    ("할머니", "grandmother"),
    ("할아버지", "grandfather"),
    ("들러리", "bridesmaid"),
    ("신부 들러리", "bridesmaid"),
    ("친구", "friends"),
    ("친구들", "friends"),
    ("남자", "man"),
    ("여자", "woman"),
    ("소녀", "girl"),
    ("소년", "boy"),
    ("강아지", "dog"),
    ("개", "dog"),
    ("고양이", "cat"),
    ("부케", "bouquet of flowers"),
    ("꽃다발", "bouquet of flowers"),
    ("부케 던지기", "bouquet toss"),
    ("꽃", "flowers"),
    ("반지", "ring"),
    ("결혼반지", "wedding rings"),
    ("결혼 반지", "wedding rings"),
    ("반지 교환", "exchange of wedding rings"),
    ("케이크", "cake"),
    ("웨딩케이크", "wedding cake"),
    ("웨딩 케이크", "wedding cake"),
    ("샴페인", "champagne"),
    ("촛불", "candles"),
    ("자동차", "car"),
    ("메이크업", "makeup"),
    ("장식", "decoration"),
    ("드레스", "dress"),
    ("원피스", "dress"),
    ("웨딩드레스", "wedding dress"),
    ("웨딩 드레스", "wedding dress"),
    ("한복", "hanbok"),
    ("면사포", "veil"),
    ("베일", "veil"),
    ("정장", "suit"),
    ("양복", "suit"),
    ("셔츠", "shirt"),
    ("재킷", "jacket"),
    ("자켓", "jacket"),
    ("코트", "coat"),
    ("바지", "trousers"),
    ("치마", "skirt"),
    ("신발", "shoes"),
    ("구두", "shoes"),
    ("모자", "hat"),
    ("넥타이", "tie"),
    ("나비넥타이", "bow tie"),
    ("안경", "glasses"),
    ("선글라스", "sunglasses"),
    ("우산", "umbrella"),
    ("빨간", "red"),
    ("빨간색", "red"),
    ("빨강", "red"),
    ("파란", "blue"),
    ("파란색", "blue"),
    ("파랑", "blue"),
    ("초록", "green"),
    ("초록색", "green"),
    ("녹색", "green"),
    ("노란", "yellow"),
    ("노란색", "yellow"),
    ("노랑", "yellow"),
    ("검은", "black"),
    ("검은색", "black"),
    ("검정", "black"),
    ("검정색", "black"),
    ("하얀", "white"),
    ("하얀색", "white"),
    ("흰", "white"),
    ("흰색", "white"),
    ("분홍", "pink"),
    ("분홍색", "pink"),
    ("핑크", "pink"),
    ("핑크색", "pink"),
    ("보라", "purple"),
    ("보라색", "purple"),
    ("주황색", "orange"),
    ("회색", "gray"),
    ("갈색", "brown"),
    ("금색", "gold"),
    ("은색", "silver"),
    ("베이지", "beige"),
    ("베이지색", "beige"),
    ("교회", "church"),
    ("성당", "church"),
    ("예배당", "chapel"),
    ("해변", "beach"),
    ("바닷가", "beach"),
    ("바다", "sea"),
    ("산", "mountain"),
    ("숲", "forest"),
    ("정원", "garden"),
    ("도시", "city"),
    ("거리", "street"),
    ("들판", "field"),
    ("공원", "park"),
    ("호수", "lake"),
    ("무대", "stage"),
    ("식당", "restaurant"),
    ("레스토랑", "restaurant"),
    ("예식", "ceremony"),
    ("결혼식", "wedding"),
    ("웨딩", "wedding"),
    ("피로연", "wedding reception"),
    ("리셉션", "wedding reception"),
    ("퍼스트 댄스", "first dance"),
    ("퍼스트댄스", "first dance"),
    ("첫 댄스", "first dance"),
    ("춤", "dancing"),
    ("댄스", "dancing"),
    ("키스", "kiss"),
    ("입맞춤", "kiss"),
    ("포옹", "hug"),
    ("미소", "smiling"),
    ("웃음", "laughing"),
    ("눈물", "tears"),
    ("축사", "speech"),
    ("건배", "toast"),
    ("저녁 식사", "dinner"),
    ("파티", "party"),
    ("준비", "getting ready"),
    ("인물 사진", "portrait"),
    ("단체 사진", "group photo"),
    ("단체사진", "group photo"),
    ("흑백", "black and white"),
    ("흑백 사진", "black and white photo"),
    ("생일", "birthday party"),
    ("노을", "sunset"),
    ("석양", "sunset"),
    ("일몰", "sunset"),
    ("해질녘", "sunset"),
    ("일출", "sunrise"),
    ("태양", "sun"),
    ("밤", "night"),
    ("비", "rain"),
    ("눈", "snow"),
    ("역광", "backlit"),
    ("실루엣", "silhouette"),
    // ---- Traditional Chinese -----------------------------------------------
    ("新娘捧花", "bridal bouquet"),
    ("捧花", "bouquet of flowers"),
    ("丟捧花", "bouquet toss"),
    ("拋捧花", "bouquet toss"),
    ("情侶", "couple"),
    ("夫妻", "couple"),
    ("新婚夫妻", "bride and groom"),
    ("小孩", "child"),
    ("嬰兒", "baby"),
    ("寶寶", "baby"),
    ("全家福", "family portrait"),
    ("賓客", "guests"),
    ("父親", "father"),
    ("母親", "mother"),
    ("爸爸", "father"),
    ("媽媽", "mother"),
    ("奶奶", "grandmother"),
    ("爺爺", "grandfather"),
    ("貓", "cat"),
    ("鮮花", "flowers"),
    ("婚禮蛋糕", "wedding cake"),
    ("結婚蛋糕", "wedding cake"),
    ("交換戒指", "exchange of wedding rings"),
    ("香檳", "champagne"),
    ("蠟燭", "candles"),
    ("汽車", "car"),
    ("化妝", "makeup"),
    ("髮型", "hairstyle"),
    ("裝飾", "decoration"),
    ("婚紗", "wedding dress"),
    ("白紗", "wedding dress"),
    ("洋裝", "dress"),
    ("禮服", "formal dress"),
    ("頭紗", "veil"),
    ("西裝", "suit"),
    ("鞋子", "shoes"),
    ("襯衫", "shirt"),
    ("褲子", "trousers"),
    ("領帶", "tie"),
    ("領結", "bow tie"),
    ("太陽眼鏡", "sunglasses"),
    ("墨鏡", "sunglasses"),
    ("雨傘", "umbrella"),
    ("白洋裝", "white dress"),
    ("紅洋裝", "red dress"),
    ("藍洋裝", "blue dress"),
    ("黑洋裝", "black dress"),
    ("紅色", "red"),
    ("藍色", "blue"),
    ("綠色", "green"),
    ("黃色", "yellow"),
    ("橘色", "orange"),
    ("咖啡色", "brown"),
    ("海灘", "beach"),
    ("沙灘", "beach"),
    ("海邊", "beach"),
    ("花園", "garden"),
    ("餐廳", "restaurant"),
    ("儀式", "ceremony"),
    ("婚禮", "wedding"),
    ("親吻", "kiss"),
    ("擁抱", "hug"),
    ("眼淚", "tears"),
    ("致詞", "speech"),
    ("派對", "party"),
    ("準備", "getting ready"),
    ("團體照", "group photo"),
    ("大合照", "group photo"),
    ("合照", "group photo"),
    ("生日", "birthday party"),
    ("夕陽", "sunset"),
    // ---- Norwegian Bokmål --------------------------------------------------
    ("brud", "bride"),
    ("bruden", "bride"),
    ("brudgom", "groom"),
    ("brudgommen", "groom"),
    ("brudepar", "bride and groom"),
    ("brudeparet", "bride and groom"),
    ("paret", "couple"),
    ("barna", "children"),
    ("barnet", "child"),
    ("familien", "family"),
    ("gjester", "guests"),
    ("gjestene", "guests"),
    ("foreldre", "parents"),
    ("mor", "mother"),
    ("mamma", "mother"),
    ("pappa", "father"),
    ("bestemor", "grandmother"),
    ("bestefar", "grandfather"),
    ("forlover", "best man"),
    ("forlovere", "witnesses"),
    ("brudepike", "bridesmaid"),
    ("brudepiker", "bridesmaids"),
    ("kvinne", "woman"),
    ("mann", "man"),
    ("jente", "girl"),
    ("gutt", "boy"),
    ("venner", "friends"),
    ("venninner", "friends"),
    ("hunden", "dog"),
    ("katt", "cat"),
    ("katten", "cat"),
    ("brudebukett", "bridal bouquet"),
    ("brudebuketten", "bridal bouquet"),
    ("bukett", "bouquet of flowers"),
    ("buketten", "bouquet of flowers"),
    ("blomster", "flowers"),
    ("blomst", "flower"),
    ("gifteringer", "wedding rings"),
    ("ringer", "rings"),
    ("bryllupskake", "wedding cake"),
    ("kake", "cake"),
    ("stearinlys", "candles"),
    ("bil", "car"),
    ("bilen", "car"),
    ("sminke", "makeup"),
    ("pynt", "decoration"),
    ("brudekjole", "wedding dress"),
    ("kjole", "dress"),
    ("kjolen", "dress"),
    ("slør", "veil"),
    ("jakke", "jacket"),
    ("skjorte", "shirt"),
    ("bukse", "trousers"),
    ("skjørt", "skirt"),
    ("sko", "shoes"),
    ("sløyfe", "bow tie"),
    ("briller", "glasses"),
    ("solbriller", "sunglasses"),
    ("paraply", "umbrella"),
    ("bunad", "norwegian folk costume"),
    ("rød", "red"),
    ("rødt", "red"),
    ("blå", "blue"),
    ("blått", "blue"),
    ("grønn", "green"),
    ("grønt", "green"),
    ("gul", "yellow"),
    ("gult", "yellow"),
    ("svart", "black"),
    ("hvit", "white"),
    ("hvitt", "white"),
    ("lilla", "purple"),
    ("oransje", "orange"),
    ("grå", "gray"),
    ("grått", "gray"),
    ("sølv", "silver"),
    ("kirke", "church"),
    ("kirken", "church"),
    ("rådhus", "town hall"),
    ("stranden", "beach"),
    ("hav", "sea"),
    ("havet", "sea"),
    ("fjell", "mountain"),
    ("fjellet", "mountain"),
    ("skog", "forest"),
    ("skogen", "forest"),
    ("slott", "castle"),
    ("innsjø", "lake"),
    ("elv", "river"),
    ("byen", "city"),
    ("scenen", "stage"),
    ("vielse", "ceremony"),
    ("seremoni", "ceremony"),
    ("bryllup", "wedding"),
    ("brudevals", "first dance"),
    ("første dans", "first dance"),
    ("dansen", "dancing"),
    ("kyss", "kiss"),
    ("kysset", "kiss"),
    ("klem", "hug"),
    ("smil", "smiling"),
    ("tårer", "tears"),
    ("skål", "toast"),
    ("middag", "dinner"),
    ("fest", "party"),
    ("forberedelser", "getting ready"),
    ("portrett", "portrait"),
    ("gruppebilde", "group photo"),
    ("gruppebilder", "group photo"),
    ("svart-hvitt", "black and white"),
    ("svarthvitt", "black and white"),
    ("bursdag", "birthday party"),
    ("solnedgang", "sunset"),
    ("solnedgangen", "sunset"),
    ("soloppgang", "sunrise"),
    ("natt", "night"),
    ("regn", "rain"),
    ("snø", "snow"),
    ("snøen", "snow"),
    ("motlys", "backlit"),
    ("silhuett", "silhouette"),
    // ---- Danish ------------------------------------------------------------
    ("bruden og gommen", "bride and groom"),
    ("gommen", "groom"),
    ("gom", "groom"),
    ("brudeparret", "bride and groom"),
    ("børn", "children"),
    ("børnene", "children"),
    ("barnets", "child"),
    ("gaester", "guests"),
    ("gaesterne", "guests"),
    ("foraeldre", "parents"),
    ("mor og far", "parents"),
    ("bedstemor", "grandmother"),
    ("bedstefar", "grandfather"),
    ("brudepige", "bridesmaid"),
    ("brudepiger", "bridesmaids"),
    ("kvinde", "woman"),
    ("mand", "man"),
    ("pige", "girl"),
    ("dreng", "boy"),
    ("veninder", "friends"),
    ("kat", "cat"),
    ("brudebuket", "bridal bouquet"),
    ("buket", "bouquet of flowers"),
    ("vielsesringe", "wedding rings"),
    ("bryllupskage", "wedding cake"),
    ("kage", "cake"),
    ("jakkesaet", "suit"),
    ("bukser", "trousers"),
    ("nederdel", "skirt"),
    ("grøn", "green"),
    ("blåt", "blue"),
    ("hvid", "white"),
    ("hvidt", "white"),
    ("lyserød", "pink"),
    ("lyserødt", "pink"),
    ("guld", "gold"),
    ("sorte", "black"),
    ("sort kjole", "black dress"),
    ("sort hund", "black dog"),
    ("sort jakkesaet", "black suit"),
    ("rådhuset", "town hall"),
    ("bjerg", "mountain"),
    ("bjerge", "mountains"),
    ("skov", "forest"),
    ("skoven", "forest"),
    ("sø", "lake"),
    ("søen", "lake"),
    ("gaden", "street"),
    ("kys", "kiss"),
    ("kram", "hug"),
    ("krammer", "hug"),
    ("aftensmad", "dinner"),
    ("portraet", "portrait"),
    ("gruppebillede", "group photo"),
    ("gruppebilleder", "group photo"),
    ("sort-hvid", "black and white"),
    ("sort hvid", "black and white"),
    ("fødselsdag", "birthday party"),
    ("solopgang", "sunrise"),
    ("sne", "snow"),
    ("sneen", "snow"),
    ("modlys", "backlit"),
    // ---- Finnish -----------------------------------------------------------
    ("morsian", "bride"),
    ("morsiamen", "bride"),
    ("sulhanen", "groom"),
    ("haapari", "bride and groom"),
    ("pariskunta", "couple"),
    ("lapsi", "child"),
    ("lapset", "children"),
    ("vauva", "baby"),
    ("perhe", "family"),
    ("perheen", "family"),
    ("vieraat", "guests"),
    ("vanhemmat", "parents"),
    ("aiti", "mother"),
    ("isoaiti", "grandmother"),
    ("isoisa", "grandfather"),
    ("mummo", "grandmother"),
    ("ukki", "grandfather"),
    ("bestman", "best man"),
    ("kaaso", "bridesmaid"),
    ("kaasot", "bridesmaids"),
    ("nainen", "woman"),
    ("mies", "man"),
    ("tytto", "girl"),
    ("poika", "boy"),
    ("ystavat", "friends"),
    ("koira", "dog"),
    ("kissa", "cat"),
    ("kimppu", "bouquet of flowers"),
    ("haakimppu", "bridal bouquet"),
    ("morsiuskimppu", "bridal bouquet"),
    ("kukka", "flower"),
    ("kukat", "flowers"),
    ("kukkia", "flowers"),
    ("sormus", "ring"),
    ("sormukset", "rings"),
    ("vihkisormukset", "wedding rings"),
    ("haakakku", "wedding cake"),
    ("kakku", "cake"),
    ("samppanja", "champagne"),
    ("kynttilat", "candles"),
    ("meikki", "makeup"),
    ("koristeet", "decoration"),
    ("mekko", "dress"),
    ("haapuku", "wedding dress"),
    ("haamekko", "wedding dress"),
    ("huntu", "veil"),
    ("puku", "suit"),
    ("paita", "shirt"),
    ("takki", "jacket"),
    ("housut", "trousers"),
    ("hame", "skirt"),
    ("kengat", "shoes"),
    ("hattu", "hat"),
    ("solmio", "tie"),
    ("rusetti", "bow tie"),
    ("silmalasit", "glasses"),
    ("aurinkolasit", "sunglasses"),
    ("punainen", "red"),
    ("punaiset", "red"),
    ("punaisessa", "red"),
    ("sininen", "blue"),
    ("siniset", "blue"),
    ("sinisessa", "blue"),
    ("vihrea", "green"),
    ("vihreat", "green"),
    ("keltainen", "yellow"),
    ("keltaiset", "yellow"),
    ("musta", "black"),
    ("mustat", "black"),
    ("mustassa", "black"),
    ("valkoinen", "white"),
    ("valkoiset", "white"),
    ("valkoisessa", "white"),
    ("vaaleanpunainen", "pink"),
    ("violetti", "purple"),
    ("oranssi", "orange"),
    ("harmaa", "gray"),
    ("ruskea", "brown"),
    ("kultainen", "gold"),
    ("hopeinen", "silver"),
    ("kirkko", "church"),
    ("kirkossa", "church"),
    ("kappeli", "chapel"),
    ("kaupungintalo", "town hall"),
    ("ranta", "beach"),
    ("rannalla", "beach"),
    ("meri", "sea"),
    ("metsa", "forest"),
    ("metsassa", "forest"),
    ("puutarha", "garden"),
    ("puutarhassa", "garden"),
    ("linna", "castle"),
    ("jarvi", "lake"),
    ("jarvella", "lake"),
    ("joki", "river"),
    ("kaupunki", "city"),
    ("katu", "street"),
    ("pelto", "field"),
    ("puisto", "park"),
    ("puistossa", "park"),
    ("ravintola", "restaurant"),
    ("vuori", "mountain"),
    ("vihkiminen", "ceremony"),
    ("haat", "wedding"),
    ("haavalssi", "first dance"),
    ("ensitanssi", "first dance"),
    ("ensimmainen tanssi", "first dance"),
    ("tanssi", "dancing"),
    ("suudelma", "kiss"),
    ("halaus", "hug"),
    ("hymy", "smiling"),
    ("nauru", "laughing"),
    ("kyyneleet", "tears"),
    ("puhe", "speech"),
    ("malja", "toast"),
    ("illallinen", "dinner"),
    ("juhlat", "party"),
    ("valmistautuminen", "getting ready"),
    ("muotokuva", "portrait"),
    ("ryhmakuva", "group photo"),
    ("mustavalkoinen", "black and white"),
    ("syntymapaiva", "birthday party"),
    ("auringonlasku", "sunset"),
    ("auringonlaskussa", "sunset"),
    ("auringonnousu", "sunrise"),
    ("aurinko", "sun"),
    ("yolla", "night"),
    ("sade", "rain"),
    ("sateessa", "rain"),
    ("lumi", "snow"),
    ("lumessa", "snow"),
    ("vastavalo", "backlit"),
    ("siluetti", "silhouette"),
    ("mekossa", "dress"),
    ("puvussa", "suit"),
    // ---- Czech -------------------------------------------------------------
    ("nevesta", "bride"),
    ("nevesty", "bride"),
    ("nevestu", "bride"),
    ("nevestou", "bride"),
    ("zenich", "groom"),
    ("zenicha", "groom"),
    ("zenichem", "groom"),
    ("novomanzele", "bride and groom"),
    ("snoubenci", "couple"),
    ("par", "couple"),
    ("rodina", "family"),
    ("rodiny", "family"),
    ("rodinou", "family"),
    ("dite", "child"),
    ("deti", "children"),
    ("detmi", "children"),
    ("miminko", "baby"),
    ("hoste", "guests"),
    ("svatebcane", "guests"),
    ("rodice", "parents"),
    ("maminka", "mother"),
    ("matka", "mother"),
    ("tatinek", "father"),
    ("otec", "father"),
    ("babicka", "grandmother"),
    ("dedecek", "grandfather"),
    ("druzicka", "bridesmaid"),
    ("druzicky", "bridesmaids"),
    ("svedek", "best man"),
    ("zena", "woman"),
    ("muz", "man"),
    ("holcicka", "girl"),
    ("chlapec", "boy"),
    ("pratele", "friends"),
    ("kamaradi", "friends"),
    ("pes", "dog"),
    ("psem", "dog"),
    ("kocka", "cat"),
    ("kytice", "bouquet of flowers"),
    ("kytici", "bouquet of flowers"),
    ("svatebni kytice", "bridal bouquet"),
    ("hazeni kytice", "bouquet toss"),
    ("kvetiny", "flowers"),
    ("kvetinami", "flowers"),
    ("kvetina", "flower"),
    ("prsten", "ring"),
    ("prstynek", "ring"),
    ("prsteny", "rings"),
    ("prstynky", "rings"),
    ("snubni prsteny", "wedding rings"),
    ("vymena prstenu", "exchange of wedding rings"),
    ("dort", "cake"),
    ("svatebni dort", "wedding cake"),
    ("sampanske", "champagne"),
    ("svicky", "candles"),
    ("liceni", "makeup"),
    ("vyzdoba", "decoration"),
    ("saty", "dress"),
    ("satech", "dress"),
    ("svatebni saty", "wedding dress"),
    ("zavoj", "veil"),
    ("oblek", "suit"),
    ("obleku", "suit"),
    ("kosile", "shirt"),
    ("sako", "jacket"),
    ("kabat", "coat"),
    ("kalhoty", "trousers"),
    ("sukne", "skirt"),
    ("boty", "shoes"),
    ("klobouk", "hat"),
    ("kravata", "tie"),
    ("motylek", "bow tie"),
    ("bryle", "glasses"),
    ("slunecni bryle", "sunglasses"),
    ("destnik", "umbrella"),
    ("kostel", "church"),
    ("kostele", "church"),
    ("kaple", "chapel"),
    ("radnice", "town hall"),
    ("plaz", "beach"),
    ("plazi", "beach"),
    ("more", "sea"),
    ("hory", "mountains"),
    ("horach", "mountains"),
    ("lese", "forest"),
    ("zahrada", "garden"),
    ("zahrade", "garden"),
    ("zamek", "castle"),
    ("zamku", "castle"),
    ("hrad", "castle"),
    ("mesto", "city"),
    ("meste", "city"),
    ("ulice", "street"),
    ("jezero", "lake"),
    ("reka", "river"),
    ("parku", "park"),
    ("jeviste", "stage"),
    ("restaurace", "restaurant"),
    ("obrad", "ceremony"),
    ("svatba", "wedding"),
    ("svatby", "wedding"),
    ("svatbe", "wedding"),
    ("prvni tanec", "first dance"),
    ("tanec", "dancing"),
    ("polibek", "kiss"),
    ("libani", "kiss"),
    ("objeti", "hug"),
    ("usmev", "smiling"),
    ("smich", "laughing"),
    ("slzy", "tears"),
    ("proslov", "speech"),
    ("pripitek", "toast"),
    ("vecere", "dinner"),
    ("vecirek", "party"),
    ("oslava", "party"),
    ("pripravy", "getting ready"),
    ("portret", "portrait"),
    ("skupinova fotka", "group photo"),
    ("skupinove foto", "group photo"),
    ("cernobila", "black and white"),
    ("cernobile", "black and white"),
    ("narozeniny", "birthday party"),
    ("zapad slunce", "sunset"),
    ("zapadu slunce", "sunset"),
    ("vychod slunce", "sunrise"),
    ("slunce", "sun"),
    ("noc", "night"),
    ("noci", "night"),
    ("dest", "rain"),
    ("desti", "rain"),
    ("snih", "snow"),
    ("snehu", "snow"),
    ("protisvetlo", "backlit"),
    ("silueta", "silhouette"),
    ("sedy", "gray"),
    ("sede", "gray"),
    ("sedych", "gray"),
    // ---- Turkish -----------------------------------------------------------
    ("gelin", "bride"),
    ("gelinin", "bride"),
    ("gelini", "bride"),
    ("damat", "groom"),
    ("damadin", "groom"),
    ("gelin ve damat", "bride and groom"),
    ("gelin damat", "bride and groom"),
    ("cift", "couple"),
    ("aile", "family"),
    ("ailesi", "family"),
    ("cocuk", "child"),
    ("cocuklar", "children"),
    ("bebek", "baby"),
    ("misafirler", "guests"),
    ("davetliler", "guests"),
    ("gelinin annesi", "mother of the bride"),
    ("gelinin babasi", "father of the bride"),
    ("babaanne", "grandmother"),
    ("anneanne", "grandmother"),
    ("buyukanne", "grandmother"),
    ("nedime", "bridesmaid"),
    ("nedimeler", "bridesmaids"),
    ("sagdic", "best man"),
    ("kadin", "woman"),
    ("erkek", "man"),
    ("kiz cocugu", "girl"),
    ("erkek cocugu", "boy"),
    ("arkadaslar", "friends"),
    ("kopek", "dog"),
    ("kedi", "cat"),
    ("gelin buketi", "bridal bouquet"),
    ("gelin cicegi", "bridal bouquet"),
    ("cicek", "flower"),
    ("cicekler", "flowers"),
    ("yuzuk", "ring"),
    ("yuzukler", "rings"),
    ("alyans", "wedding rings"),
    ("alyanslar", "wedding rings"),
    ("dugun pastasi", "wedding cake"),
    ("pasta kesimi", "wedding cake cutting"),
    ("sampanya", "champagne"),
    ("mumlar", "candles"),
    ("araba", "car"),
    ("makyaj", "makeup"),
    ("susleme", "decoration"),
    ("elbise", "dress"),
    ("elbiseli", "dress"),
    ("gelinlik", "wedding dress"),
    ("duvak", "veil"),
    ("takim elbise", "suit"),
    ("damatlik", "suit"),
    ("gomlek", "shirt"),
    ("ceket", "jacket"),
    ("pantolon", "trousers"),
    ("etek", "skirt"),
    ("ayakkabi", "shoes"),
    ("sapka", "hat"),
    ("kravat", "tie"),
    ("papyon", "bow tie"),
    ("gozluk", "glasses"),
    ("gunes gozlugu", "sunglasses"),
    ("semsiye", "umbrella"),
    ("kirmizi", "red"),
    ("mavi", "blue"),
    ("yesil", "green"),
    ("sari", "yellow"),
    ("siyah", "black"),
    ("beyaz", "white"),
    ("pembe", "pink"),
    ("mor elbise", "purple dress"),
    ("mor cicekler", "purple flowers"),
    ("turuncu", "orange"),
    ("kahverengi", "brown"),
    ("altin", "gold"),
    ("gumus", "silver"),
    ("bej", "beige"),
    ("cami", "mosque"),
    ("kilise", "church"),
    ("plaj", "beach"),
    ("sahil", "beach"),
    ("kumsal", "beach"),
    ("deniz", "sea"),
    ("dag", "mountain"),
    ("daglar", "mountains"),
    ("orman", "forest"),
    ("bahce", "garden"),
    ("bahcede", "garden"),
    ("sehir", "city"),
    ("sokak", "street"),
    ("gol", "lake"),
    ("nehir", "river"),
    ("tarla", "field"),
    ("sahne", "stage"),
    ("restoran", "restaurant"),
    ("belediye", "town hall"),
    ("dugun", "wedding"),
    ("nikah", "wedding ceremony"),
    ("kina gecesi", "henna night"),
    ("toren", "ceremony"),
    ("ilk dans", "first dance"),
    ("dans eden", "dancing"),
    ("opucuk", "kiss"),
    ("opusme", "kiss"),
    ("sarilma", "hug"),
    ("kucaklasma", "hug"),
    ("gulumseme", "smiling"),
    ("kahkaha", "laughing"),
    ("gozyasi", "tears"),
    ("gozyaslari", "tears"),
    ("konusma", "speech"),
    ("aksam yemegi", "dinner"),
    ("kutlama", "party"),
    ("hazirlik", "getting ready"),
    ("portre", "portrait"),
    ("grup fotografi", "group photo"),
    ("toplu fotograf", "group photo"),
    ("siyah beyaz", "black and white"),
    ("dogum gunu", "birthday party"),
    ("gun batimi", "sunset"),
    ("gun batiminda", "sunset"),
    ("gun dogumu", "sunrise"),
    ("gunes", "sun"),
    ("gece", "night"),
    ("yagmur", "rain"),
    ("kar", "snow"),
    ("karda", "snow"),
    ("ters isik", "backlit"),
    ("siluet", "silhouette"),
    // ---- Ukrainian ---------------------------------------------------------
    ("наречена", "bride"),
    ("нареченої", "bride"),
    ("наречену", "bride"),
    ("нареченою", "bride"),
    ("наречений", "groom"),
    ("нареченого", "groom"),
    ("нареченим", "groom"),
    ("молодята", "bride and groom"),
    ("молодят", "bride and groom"),
    ("наречені", "bride and groom"),
    ("подружжя", "couple"),
    ("родина", "family"),
    ("родини", "family"),
    ("родину", "family"),
    ("родиною", "family"),
    ("сім я", "family"),
    ("сім ї", "family"),
    ("діти", "children"),
    ("дітей", "children"),
    ("дітьми", "children"),
    ("дитина", "child"),
    ("дитину", "child"),
    ("немовля", "baby"),
    ("малюк", "baby"),
    ("гості", "guests"),
    ("батько", "father"),
    ("тато", "father"),
    ("мати", "mother"),
    ("матір", "mother"),
    ("батьки", "parents"),
    ("бабуся", "grandmother"),
    ("дідусь", "grandfather"),
    ("дружка", "bridesmaid"),
    ("дружки", "bridesmaids"),
    ("чоловік", "man"),
    ("жінка", "woman"),
    ("дівчина", "girl"),
    ("дівчинка", "girl"),
    ("хлопчик", "boy"),
    ("друзі", "friends"),
    ("собакою", "dog"),
    ("кіт", "cat"),
    ("кішка", "cat"),
    ("букет нареченої", "bridal bouquet"),
    ("кидання букета", "bouquet toss"),
    ("квіти", "flowers"),
    ("квітами", "flowers"),
    ("квітка", "flower"),
    ("каблучка", "ring"),
    ("каблучки", "rings"),
    ("обручки", "wedding rings"),
    ("обмін обручками", "exchange of wedding rings"),
    ("весільний торт", "wedding cake"),
    ("шампанське", "champagne"),
    ("свічки", "candles"),
    ("авто", "car"),
    ("макіяж", "makeup"),
    ("прикраси", "decoration"),
    ("сукня", "dress"),
    ("сукні", "dress"),
    ("сукню", "dress"),
    ("плаття", "dress"),
    ("весільна сукня", "wedding dress"),
    ("вишиванка", "embroidered shirt"),
    ("сорочка", "shirt"),
    ("сорочці", "shirt"),
    ("піджак", "jacket"),
    ("пальто", "coat"),
    ("штани", "trousers"),
    ("спідниця", "skirt"),
    ("взуття", "shoes"),
    ("туфлі", "shoes"),
    ("капелюх", "hat"),
    ("краватка", "tie"),
    ("метелик", "bow tie"),
    ("окуляри", "glasses"),
    ("сонцезахисні окуляри", "sunglasses"),
    ("сонячні окуляри", "sunglasses"),
    ("парасоля", "umbrella"),
    ("церква", "church"),
    ("церкві", "church"),
    ("пляжі", "beach"),
    ("морі", "sea"),
    ("горі", "mountain"),
    ("ліс", "forest"),
    ("лісі", "forest"),
    ("місто", "city"),
    ("місті", "city"),
    ("вулиця", "street"),
    ("вулиці", "street"),
    ("полі", "field"),
    ("парку", "park"),
    ("озері", "lake"),
    ("річка", "river"),
    ("річки", "river"),
    ("сцені", "stage"),
    ("ресторані", "restaurant"),
    ("ратуша", "town hall"),
    ("церемонія", "ceremony"),
    ("весілля", "wedding"),
    ("весіллі", "wedding"),
    ("збори", "getting ready"),
    ("перший танець", "first dance"),
    ("перший танок", "first dance"),
    ("танець", "dancing"),
    ("танці", "dancing"),
    ("танцюють", "dancing"),
    ("поцілунок", "kiss"),
    ("обійми", "hug"),
    ("усмішка", "smiling"),
    ("посмішка", "smiling"),
    ("сміх", "laughing"),
    ("сльози", "tears"),
    ("промова", "speech"),
    ("вечеря", "dinner"),
    ("вечірка", "party"),
    ("групове фото", "group photo"),
    ("групові фото", "group photo"),
    ("чорно-біле", "black and white"),
    ("чорно-біла", "black and white"),
    ("день народження", "birthday party"),
    ("захід сонця", "sunset"),
    ("заході сонця", "sunset"),
    ("схід сонця", "sunrise"),
    ("сонце", "sun"),
    ("ніч", "night"),
    ("вночі", "night"),
    ("дощ", "rain"),
    ("сніг", "snow"),
    ("силует", "silhouette"),
    ("синя", "blue"),
    ("синій", "blue"),
    ("синє", "blue"),
    ("сині", "blue"),
    ("синю", "blue"),
    ("синьої", "blue"),
    ("синіх", "blue"),
    ("зелений", "green"),
    ("зелена", "green"),
    ("зелене", "green"),
    ("сірий", "gray"),
    ("сіра", "gray"),
    ("сіре", "gray"),
];

/// Little words that carry no meaning for CLIP.
const STOP_WORDS: &[&str] = &[
    "le", "la", "les", "l", "un", "une", "des", "de", "du", "d", "et", "avec", "sur", "dans", "en", "au", "aux", "el",
    "los", "las", "una", "y", "con", "del", "der", "die", "das", "ein", "eine", "und", "mit", "im", "il", "lo", "gli",
    "e", "con", "nel", "della", "dei", "的", "在", "和", "与", "有", "下", "上", "里", "中", "穿", "着", "в", "во",
    "на", "с", "со", "и", "у", "к", "по", "под", "для", "из", "от", "за", "の", "と", "を", "に", "で", "は", "が",
    "も", "や", "へ", "た", "から", "まで", "은", "는", "이", "가", "을", "를", "과", "와", "의", "에", "도", "만",
    "로", "들", "랑", "에서", "으로", "하고", "속", "위", "與", "著", "裡", "裏", "穿著", "og", "på", "med", "av",
    "det", "af", "ved", "ja", "kanssa", "v", "ve", "pri", "ile", "bir", "icinde", "з", "зі", "із", "та", "і", "й",
    "до", "біля",
];

/// English colours of the prompt ("rose" and "beige" are also French): each
/// goes right before its noun.
const COLOURS: &[&str] = &[
    "red", "blue", "green", "yellow", "black", "white", "pink", "rose", "purple", "orange", "gray", "grey", "brown",
    "gold", "silver", "beige",
];

/// German colours come before their noun ("rotes Kleid"); French, Spanish
/// and Italian ones after it ("robe rouge").
const COLOURS_BEFORE: &[&str] = &[
    "rot",
    "blau",
    "grun",
    "gelb",
    "schwarz",
    "weiss",
    "grau",
    "braun",
    "silber",
    "silbern",
    "gul",
    "gult",
    "svart",
    "hvit",
    "hvitt",
    "lilla",
    "oransje",
    "gull",
    "hvid",
    "hvidt",
    "guld",
    "sorte",
    "punainen",
    "punaiset",
    "punaisessa",
    "sininen",
    "siniset",
    "sinisessa",
    "vihrea",
    "vihreat",
    "keltainen",
    "keltaiset",
    "musta",
    "mustat",
    "mustassa",
    "valkoinen",
    "valkoiset",
    "valkoisessa",
    "vaaleanpunainen",
    "violetti",
    "oranssi",
    "harmaa",
    "ruskea",
    "kultainen",
    "hopeinen",
    "sedy",
    "sede",
    "sedych",
    "kirmizi",
    "mavi",
    "yesil",
    "sari",
    "siyah",
    "beyaz",
    "pembe",
    "turuncu",
    "kahverengi",
    "altin",
    "gumus",
    "bej",
];

/// Whether this colour of the glossary comes before its noun: also in every
/// language of the glossary that isn't written in the Latin alphabet.
fn colour_first(key: &str) -> bool {
    !key.is_ascii()
        || COLOURS_BEFORE.contains(&key)
        || COLOUR_STEMS.iter().any(|(stems, _)| stems.iter().any(|(stem, _)| *stem == key))
}

/// What separates words besides spaces.
const PUNCTUATION: &str = "'’ʼ,;.!?\"«»„“”()，。、；：！？（）《》「」『』・";

fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars().flat_map(char::to_lowercase) {
        match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' => out.push('a'),
            'é' | 'è' | 'ê' | 'ë' | 'ě' => out.push('e'),
            'î' | 'ï' | 'í' | 'ì' | 'ı' => out.push('i'),
            // The dot that lowercasing leaves on the Turkish "İ".
            '\u{307}' => {}
            'ô' | 'ö' | 'ó' | 'ò' | 'õ' => out.push('o'),
            'ù' | 'û' | 'ü' | 'ú' | 'ů' => out.push('u'),
            'ç' | 'č' => out.push('c'),
            'ď' => out.push('d'),
            'ğ' => out.push('g'),
            'ñ' | 'ň' => out.push('n'),
            'ř' => out.push('r'),
            'š' | 'ş' => out.push('s'),
            'ť' => out.push('t'),
            'ý' => out.push('y'),
            'ž' => out.push('z'),
            'ё' => out.push('е'),
            'ß' => out.push_str("ss"),
            'œ' => out.push_str("oe"),
            'æ' => out.push_str("ae"),
            c if PUNCTUATION.contains(c) => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// Keys that are also first names or English words once accents are folded
/// ("Marie", "scene"): they only match when the photographer typed the
/// accent ("marié", "scène").
const ACCENT_REQUIRED: &[&str] = &["marie", "maries", "scene", "more", "par", "sari", "gol", "kopek"];

/// Endings of an inflected colour. The Cyrillic ones never match a Latin word.
const COLOUR_ENDINGS: &[&str] = &[
    "s", "e", "es", "en", "er", "em", "ый", "ий", "ой", "ая", "яя", "ое", "ее", "ые", "ие", "ого", "его", "ому", "ему",
    "ым", "им", "ом", "ем", "ую", "юю", "ых", "их", "ыми", "ими",
];

/// Colours that take endings of their own: the stems of a language, and the
/// endings that only go with them ("cerven" + "ou").
type ColourStems = (&'static [(&'static str, &'static str)], &'static [&'static str]);
const COLOUR_STEMS: &[ColourStems] = &[
    // Czech.
    (
        &[
            ("cerven", "red"),
            ("modr", "blue"),
            ("zelen", "green"),
            ("zlut", "yellow"),
            ("cern", "black"),
            ("bil", "white"),
            ("ruzov", "pink"),
            ("fialov", "purple"),
            ("oranzov", "orange"),
            ("hned", "brown"),
            ("zlat", "gold"),
            ("stribrn", "silver"),
            ("bezov", "beige"),
        ],
        &["y", "a", "e", "ou", "eho", "emu", "ym", "ych", "ymi"],
    ),
    // Ukrainian.
    (
        &[
            ("червон", "red"),
            ("блакитн", "blue"),
            ("жовт", "yellow"),
            ("чорн", "black"),
            ("біл", "white"),
            ("рожев", "pink"),
            ("помаранчев", "orange"),
            ("срібн", "silver"),
        ],
        &["ий", "а", "е", "і", "ої", "у", "ою", "ого", "ому", "ій", "им", "их", "ими"],
    ),
];

/// Glossary entry of an inflected colour: "bleues" → "bleu", "rotes" → "rot",
/// "rojas" → "roja", "красное" → "красн".
fn inflected_colour(word: &str) -> Option<(&'static str, &'static str)> {
    let common = COLOUR_ENDINGS.iter().find_map(|end| {
        let stem = word.strip_suffix(end)?;
        GLOSSARY.iter().copied().find(|&(key, en)| key == stem && COLOURS.contains(&en))
    });
    common.or_else(|| {
        COLOUR_STEMS.iter().find_map(|&(stems, endings)| {
            stems.iter().copied().find(|(stem, _)| word.strip_prefix(stem).is_some_and(|end| endings.contains(&end)))
        })
    })
}

fn is_han(c: char) -> bool {
    ('\u{4e00}'..='\u{9fff}').contains(&c)
}

fn is_hangul(c: char) -> bool {
    ('\u{ac00}'..='\u{d7a3}').contains(&c)
}

fn is_katakana(c: char) -> bool {
    ('\u{30a1}'..='\u{30fa}').contains(&c) || c == 'ー'
}

/// A letter of a script that doesn't put a space between all its words:
/// Chinese, Japanese and Korean.
fn is_joined(c: char) -> bool {
    is_han(c) || is_hangul(c) || is_katakana(c) || ('\u{3041}'..='\u{3096}').contains(&c)
}

/// Whether `text` is only little words: "的", "での", "에서".
fn only_little_words(text: &str) -> bool {
    STOP_WORDS.contains(&text) || text.chars().all(|c| STOP_WORDS.iter().any(|w| w.chars().eq([c])))
}

/// The longest glossary key `rest` starts with.
fn longest_key(rest: &str) -> Option<&'static str> {
    GLOSSARY.iter().map(|&(key, _)| key).filter(|key| rest.starts_with(key)).max_by_key(|key| key.len())
}

/// Whether `key`, found at the start of `rest` after the `unknown` characters,
/// is a word there and not a piece of a longer one: "ドレス" isn't in
/// "アドレス", "개" (dog) isn't in "무지개" (rainbow), and "山" isn't in "山田".
fn is_whole_word(key: &str, rest: &str, unknown: &str) -> bool {
    let (Some(first), Some(last)) = (key.chars().next(), key.chars().next_back()) else { return false };
    let after = &rest[key.len()..];
    let next = after.chars().next();
    let free_before = only_little_words(unknown);
    let run = after.find(|c| !is_joined(c)).map_or(after, |end| &after[..end]);
    // Little words may follow, then another word: "신부의드레스", "狗和猫".
    let word_follows = |s: &str| s.is_empty() || longest_key(s).is_some();
    let ends = word_follows(run)
        || only_little_words(run)
        || STOP_WORDS.iter().any(|w| run.strip_prefix(w).is_some_and(word_follows));
    if is_hangul(first) {
        return free_before && ends;
    }
    if is_han(first) && key.chars().count() == 1 {
        return free_before && (ends || !next.is_some_and(is_han));
    }
    let cut_before = is_katakana(first) && unknown.chars().next_back().is_some_and(is_katakana);
    let cut_after = is_katakana(last) && next.is_some_and(is_katakana) && longest_key(after).is_none();
    !cut_before && !cut_after
}

/// The query with its known Chinese, Japanese and Korean words set apart by
/// spaces, longest first: "海滩上的新娘" → "海滩 新娘". Characters between two
/// known words are kept whole (a name), or dropped when they are only little
/// words. A query without a known word in it is left as it is.
fn segment(query: &str) -> String {
    let mut out = String::with_capacity(query.len() * 2);
    let mut unknown = String::new();
    // A known word touches the unknown characters before them.
    let mut after_word = false;
    let mut rest = query;
    while let Some(c) = rest.chars().next() {
        let joined = is_joined(c);
        let known = if joined { longest_key(rest).filter(|key| is_whole_word(key, rest, &unknown)) } else { None };
        if known.is_some() || !joined {
            let touches = after_word || known.is_some();
            if !(unknown.is_empty() || touches && only_little_words(&unknown)) {
                out.push(' ');
                out.push_str(&unknown);
            }
            unknown.clear();
        }
        if let Some(key) = known {
            out.push(' ');
            out.push_str(key);
            out.push(' ');
            rest = &rest[key.len()..];
        } else {
            if joined {
                unknown.push(c);
            } else {
                out.push(c);
            }
            rest = &rest[c.len_utf8()..];
        }
        after_word = known.is_some() || joined && after_word;
    }
    if !(unknown.is_empty() || after_word && only_little_words(&unknown)) {
        out.push(' ');
        out.push_str(&unknown);
    }
    out
}

/// Items of the prompt, each colour joined to its noun.
#[derive(Default)]
struct Items {
    list: Vec<String>,
    /// A colour waiting for the word after it.
    colour: Option<String>,
}

impl Items {
    fn push(&mut self, item: String, colour_first: bool) {
        let is_colour = |s: &str| COLOURS.contains(&s);
        if is_colour(&item) {
            match self.list.last_mut() {
                // "haut rouge" → "red top".
                Some(noun) if !colour_first && self.colour.is_none() && !is_colour(noun) => {
                    *noun = format!("{item} {noun}")
                }
                _ => {
                    self.list.extend(self.colour.take());
                    self.colour = Some(item);
                }
            }
        } else {
            // "rotes Kleid" → "red dress".
            let item = match self.colour.take() {
                Some(colour) => format!("{colour} {item}"),
                None => item,
            };
            self.list.push(item);
        }
    }

    fn finish(mut self) -> Vec<String> {
        self.list.extend(self.colour.take());
        self.list
    }
}

/// English prompt for CLIP. Returns the query unchanged when nothing was
/// recognised (already English, or names).
pub fn to_clip_prompt(query: &str) -> String {
    let segmented = if query.contains(is_joined) { segment(query) } else { query.to_string() };
    let folded = fold(&segmented);
    let words: Vec<&str> = folded.split_whitespace().collect();
    let originals: Vec<String> = segmented
        .split(|c: char| c.is_whitespace() || PUNCTUATION.contains(c))
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    // Typed with an accent: folding changed the word.
    let accented = |i: usize| originals.get(i).is_some_and(|w| w.as_str() != words[i]);
    let mut items = Items::default();
    let mut translated = false;
    let mut i = 0;
    'outer: while i < words.len() {
        // Longest glossary phrase starting at i (up to 4 words).
        for n in (1..=4.min(words.len() - i)).rev() {
            let phrase = words[i..i + n].join(" ");
            if n == 1 && ACCENT_REQUIRED.contains(&phrase.as_str()) && !accented(i) {
                continue;
            }
            let entry = GLOSSARY.iter().copied().find(|&(key, _)| key == phrase);
            if let Some((key, en)) = entry.or_else(|| inflected_colour(&phrase)) {
                items.push(en.to_string(), colour_first(key));
                translated = true;
                i += n;
                continue 'outer;
            }
        }
        if !STOP_WORDS.contains(&words[i]) {
            items.push(words[i].to_string(), false);
        } else {
            translated = true;
        }
        i += 1;
    }
    let out = items.finish();
    if !translated || out.is_empty() {
        return query.trim().to_string();
    }
    format!("a photo of {}", out.join(", "))
}

#[cfg(test)]
mod tests {
    use super::to_clip_prompt;

    #[test]
    fn translates_photographer_queries() {
        assert_eq!(to_clip_prompt("mariée bouquet"), "a photo of bride, bouquet of flowers");
        assert_eq!(to_clip_prompt("Première danse des mariés"), "a photo of first dance, bride and groom");
        assert_eq!(to_clip_prompt("gâteau"), "a photo of cake");
        assert_eq!(to_clip_prompt("erster Tanz"), "a photo of first dance");
        assert_eq!(to_clip_prompt("la novia con flores"), "a photo of bride, flowers");
        assert_eq!(to_clip_prompt("coucher de soleil sur la plage"), "a photo of sunset, beach");
        assert_eq!(to_clip_prompt("新娘 手捧花"), "a photo of bride, bouquet of flowers");
        assert_eq!(to_clip_prompt("新娘手捧花"), "a photo of bride holding a bouquet of flowers");
        assert_eq!(to_clip_prompt("第一支舞 新人"), "a photo of first dance, bride and groom");
    }

    #[test]
    fn translates_russian_search_examples() {
        assert_eq!(to_clip_prompt("«Букет невесты»"), "a photo of bridal bouquet");
        assert_eq!(to_clip_prompt("Первый танец молодожёнов"), "a photo of first dance");
        assert_eq!(to_clip_prompt("семья на закате"), "a photo of family at sunset");
        assert_eq!(to_clip_prompt("белое платье"), "a photo of white dress");
        assert_eq!(to_clip_prompt("синее платье"), "a photo of blue dress");
    }

    #[test]
    fn colours_clothing_and_places() {
        assert_eq!(to_clip_prompt("haut rouge"), "a photo of red top");
        assert_eq!(to_clip_prompt("robe bleue"), "a photo of blue dress");
        assert_eq!(to_clip_prompt("église"), "a photo of church");
        assert_eq!(to_clip_prompt("plage coucher de soleil"), "a photo of beach, sunset");
        assert_eq!(to_clip_prompt("mariée en robe blanche"), "a photo of bride, white dress");
        assert_eq!(to_clip_prompt("nœud papillon noir"), "a photo of black bow tie");
        assert_eq!(to_clip_prompt("chaussures noires et costume beige"), "a photo of black shoes, beige suit");
        assert_eq!(to_clip_prompt("robe rose"), "a photo of rose dress");
        assert_eq!(to_clip_prompt("rouge"), "a photo of red");
        assert_eq!(to_clip_prompt("scène"), "a photo of stage");
        assert_eq!(to_clip_prompt("câlin dans la neige"), "a photo of hug, snow");
        assert_eq!(to_clip_prompt("vestido de novia"), "a photo of wedding dress");
        assert_eq!(to_clip_prompt("camisa blanca y corbata roja"), "a photo of white shirt, red tie");
        assert_eq!(to_clip_prompt("perro en la playa"), "a photo of dog, beach");
        assert_eq!(to_clip_prompt("rotes Kleid"), "a photo of red dress");
        assert_eq!(to_clip_prompt("Braut im weißen Kleid"), "a photo of bride, white dress");
        assert_eq!(to_clip_prompt("Brautstrauß"), "a photo of bridal bouquet");
        assert_eq!(to_clip_prompt("Standesamt"), "a photo of town hall");
        assert_eq!(to_clip_prompt("abito rosso"), "a photo of red dress");
        assert_eq!(to_clip_prompt("camicia bianca e cravatta nera"), "a photo of white shirt, black tie");
        assert_eq!(to_clip_prompt("sposa con il cane"), "a photo of bride, dog");
        assert_eq!(to_clip_prompt("红色 连衣裙"), "a photo of red dress");
        assert_eq!(to_clip_prompt("夕阳 海滩"), "a photo of sunset, beach");
    }

    #[test]
    fn chinese_without_spaces() {
        assert_eq!(to_clip_prompt("新娘，合影"), "a photo of bride, group photo");
        assert_eq!(to_clip_prompt("新郎手捧花"), "a photo of groom, bouquet of flowers");
        assert_eq!(to_clip_prompt("绿色连衣裙"), "a photo of green dress");
        assert_eq!(to_clip_prompt("红色的裙子"), "a photo of red dress");
        assert_eq!(to_clip_prompt("夕阳下的家人"), "a photo of sunset, family");
        assert_eq!(to_clip_prompt("海滩上的新娘和新郎"), "a photo of beach, bride, groom");
        assert_eq!(to_clip_prompt("“蓝色连衣裙”"), "a photo of blue dress");
        // Names and unknown words stay whole.
        assert_eq!(to_clip_prompt("王小中和新娘"), "a photo of 王小中和, bride");
        assert_eq!(to_clip_prompt("吉他"), "吉他");
        assert_eq!(to_clip_prompt("iPhone 新娘"), "a photo of iphone, bride");
    }

    #[test]
    fn russian_inflected_words() {
        assert_eq!(to_clip_prompt("невеста в белом платье"), "a photo of bride, white dress");
        assert_eq!(to_clip_prompt("красные цветы"), "a photo of red flowers");
        assert_eq!(to_clip_prompt("Жених с собакой на пляже"), "a photo of groom, dog, beach");
        assert_eq!(to_clip_prompt("чёрное платье"), "a photo of black dress");
        assert_eq!(to_clip_prompt("молодожёны"), to_clip_prompt("молодожены"));
        assert_eq!(to_clip_prompt("синяя рубашка"), "a photo of blue shirt");
        assert_eq!(to_clip_prompt("гитара"), "гитара");
    }

    #[test]
    fn japanese_search() {
        assert_eq!(to_clip_prompt("花嫁 ブーケ"), "a photo of bride, bouquet of flowers");
        assert_eq!(to_clip_prompt("白いドレスの花嫁"), "a photo of white dress, bride");
        assert_eq!(to_clip_prompt("青いドレス"), "a photo of blue dress");
        assert_eq!(to_clip_prompt("夕日と家族"), "a photo of sunset, family");
        assert_eq!(to_clip_prompt("ファーストダンス"), "a photo of first dance");
        assert_eq!(to_clip_prompt("アドレス"), "アドレス");
        assert_eq!(to_clip_prompt("山田さんと花嫁"), "a photo of 山田さんと, bride");
        assert_eq!(to_clip_prompt("赤いネクタイ"), "a photo of red tie");
    }

    #[test]
    fn korean_search() {
        assert_eq!(to_clip_prompt("신부 부케"), "a photo of bride, bouquet of flowers");
        assert_eq!(to_clip_prompt("흰색 드레스를 입은 신부"), "a photo of white dress, 입은, bride");
        assert_eq!(to_clip_prompt("파란 드레스"), "a photo of blue dress");
        assert_eq!(to_clip_prompt("노을 속 가족"), "a photo of sunset, family");
        assert_eq!(to_clip_prompt("신부와 신랑"), "a photo of bride, groom");
        assert_eq!(to_clip_prompt("해변에서 키스"), "a photo of beach, kiss");
        assert_eq!(to_clip_prompt("무지개"), "무지개");
        assert_eq!(to_clip_prompt("빨간드레스"), "a photo of red dress");
    }

    #[test]
    fn traditional_chinese_search() {
        assert_eq!(to_clip_prompt("新娘 捧花"), "a photo of bride, bouquet of flowers");
        assert_eq!(to_clip_prompt("藍色洋裝"), "a photo of blue dress");
        assert_eq!(to_clip_prompt("夕陽下的家人"), "a photo of sunset, family");
        assert_eq!(to_clip_prompt("穿著婚紗的新娘"), "a photo of wedding dress, bride");
        assert_eq!(to_clip_prompt("海邊的小孩和狗"), "a photo of beach, child, dog");
        assert_eq!(to_clip_prompt("第一支舞"), "a photo of first dance");
    }

    #[test]
    fn norwegian_bokmal_search() {
        assert_eq!(to_clip_prompt("brud bukett"), "a photo of bride, bouquet of flowers");
        assert_eq!(to_clip_prompt("blå kjole"), "a photo of blue dress");
        assert_eq!(to_clip_prompt("hvit kjole"), "a photo of white dress");
        assert_eq!(to_clip_prompt("familie i solnedgang"), "a photo of family, i, sunset");
        assert_eq!(to_clip_prompt("røde blomster"), "a photo of red flowers");
        assert_eq!(to_clip_prompt("brudevals"), "a photo of first dance");
    }

    #[test]
    fn danish_search() {
        assert_eq!(to_clip_prompt("brud buket"), "a photo of bride, bouquet of flowers");
        assert_eq!(to_clip_prompt("blå kjole"), "a photo of blue dress");
        assert_eq!(to_clip_prompt("familie ved solnedgang"), "a photo of family, sunset");
        assert_eq!(to_clip_prompt("hvidt slør"), "a photo of white veil");
        assert_eq!(to_clip_prompt("børn på stranden"), "a photo of children, beach");
        assert_eq!(to_clip_prompt("sort-hvid"), "a photo of black and white");
    }

    #[test]
    fn finnish_search() {
        assert_eq!(to_clip_prompt("morsian kimppu"), "a photo of bride, bouquet of flowers");
        assert_eq!(to_clip_prompt("sininen mekko"), "a photo of blue dress");
        assert_eq!(to_clip_prompt("perhe auringonlaskussa"), "a photo of family, sunset");
        assert_eq!(to_clip_prompt("häävalssi"), "a photo of first dance");
        assert_eq!(to_clip_prompt("morsian valkoisessa mekossa"), "a photo of bride, white dress");
        assert_eq!(to_clip_prompt("ÄITI ja lapsi"), "a photo of mother, child");
    }

    #[test]
    fn czech_search() {
        assert_eq!(to_clip_prompt("nevěsta kytice"), "a photo of bride, bouquet of flowers");
        assert_eq!(to_clip_prompt("modré šaty"), "a photo of blue dress");
        assert_eq!(to_clip_prompt("rodina při západu slunce"), "a photo of family, sunset");
        assert_eq!(to_clip_prompt("Nevěsta v bílých šatech"), "a photo of bride, white dress");
        assert_eq!(to_clip_prompt("moře"), "a photo of sea");
        assert_eq!(to_clip_prompt("more flowers"), "more flowers");
        assert_eq!(to_clip_prompt("červená kytice"), "a photo of red bouquet of flowers");
    }

    #[test]
    fn turkish_search() {
        assert_eq!(to_clip_prompt("gelin buket"), "a photo of bride, bouquet of flowers");
        assert_eq!(to_clip_prompt("mavi elbise"), "a photo of blue dress");
        assert_eq!(to_clip_prompt("gün batımında aile"), "a photo of sunset, family");
        assert_eq!(to_clip_prompt("BEYAZ ELBİSELİ GELİN"), "a photo of white dress, bride");
        assert_eq!(to_clip_prompt("KIRMIZI elbise"), "a photo of red dress");
        assert_eq!(to_clip_prompt("ilk dans"), "a photo of first dance");
        assert_eq!(to_clip_prompt("sarı çiçekler"), "a photo of yellow flowers");
        assert_eq!(to_clip_prompt("red sari"), "red sari");
    }

    #[test]
    fn ukrainian_search() {
        assert_eq!(to_clip_prompt("букет нареченої"), "a photo of bridal bouquet");
        assert_eq!(to_clip_prompt("синя сукня"), "a photo of blue dress");
        assert_eq!(to_clip_prompt("родина на заході сонця"), "a photo of family, sunset");
        assert_eq!(to_clip_prompt("Наречена в білій сукні"), "a photo of bride, white dress");
        assert_eq!(to_clip_prompt("сім’я"), "a photo of family");
        assert_eq!(to_clip_prompt("червоні квіти"), "a photo of red flowers");
        assert_eq!(to_clip_prompt("перший танець"), "a photo of first dance");
        assert_eq!(to_clip_prompt("зелена краватка"), "a photo of green tie");
    }

    #[test]
    fn glossary_keys_are_folded_and_unique() {
        let mut seen = std::collections::HashSet::new();
        for (key, _) in super::GLOSSARY {
            assert_eq!(&super::fold(key), key, "{key}");
            assert!(seen.insert(key), "duplicate key {key}");
        }
    }

    #[test]
    fn keeps_english_and_names() {
        assert_eq!(to_clip_prompt("a bride holding flowers"), "a bride holding flowers");
        assert_eq!(to_clip_prompt("Léa et Thomas"), "a photo of lea, thomas");
        assert_eq!(to_clip_prompt("Marie et Paul"), "a photo of marie, paul");
        assert_eq!(to_clip_prompt("le marié"), "a photo of groom");
        assert_eq!(to_clip_prompt("red roses"), "red roses");
        assert_eq!(to_clip_prompt("night scene"), "night scene");
    }
}
