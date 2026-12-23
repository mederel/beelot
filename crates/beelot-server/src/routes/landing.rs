//! The landing pages, one per language of the app (US-227): `/fr`, `/en`, `/nl`, ... Search engines and link previews run
//! no script, so each page is plain HTML with the words people search for in that language, `hreflang` links to the
//! others, Open Graph tags and a "Play now" link into the app in that language. The links are absolute, built from the
//! install's public URL, which is also why the server writes the pages rather than the frontend's build. `/sitemap.xml`
//! lists them and `/robots.txt` names the sitemap.

use axum::Router;
use axum::extract::State;
use axum::http::{HeaderMap, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;

use crate::app::AppState;

/// The words of one language's page.
struct Landing {
    /// The app's code of the language (`LANGUAGES` in `web/src/lib/i18n/i18n.svelte.ts`), the page's path and `hreflang`.
    code: &'static str,
    /// The language's own name, in the links between the pages.
    name: &'static str,
    /// The Open Graph locale.
    locale: &'static str,
    right_to_left: bool,
    title: &'static str,
    description: &'static str,
    heading: &'static str,
    intro: &'static str,
    /// The sections: a heading and its paragraph.
    sections: [(&'static str, &'static str); 3],
    /// The app's own words for "Play now".
    play: &'static str,
    /// The description of the preview's image.
    image_alt: &'static str,
    /// The heading of the list of game choices.
    games_heading: &'static str,
    /// The heading and sentence of the band about running one's own table.
    host_heading: &'static str,
    host_text: &'static str,
    /// The link of that band to the hosting guide, on the Pages site.
    host_link: &'static str,
    /// The footer's links: the source code and the releases, on GitHub.
    source_link: &'static str,
    releases_link: &'static str,
}

/// The game choices: proper names, the same in every language.
const GAMES: [&str; 13] = [
    "Belote",
    "Contrée",
    "Belote marocaine",
    "Bela",
    "Belot bulgare",
    "Bazar blot",
    "Pilotta",
    "Vida",
    "Klaverjas",
    "Klaberjass",
    "Schieber",
    "Coiffeur",
    "Differenzler",
];

/// The source code and the releases, on GitHub.
const REPOSITORY: &str = "https://github.com/mederel/beelot";

/// The hosting guide, on the Pages site.
const HOSTING_GUIDE: &str = "https://mederel.github.io/beelot/#host";

/// The page `hreflang="x-default"` points to: for a language that has no page.
const DEFAULT_CODE: &str = "en";

static LANDINGS: [Landing; 10] = [
    Landing {
        code: "fr",
        name: "Français",
        locale: "fr_FR",
        right_to_left: false,
        title: "Belote en ligne gratuite : belote, contrée et coinche | Beelot",
        description: "Jouez à la belote en ligne gratuitement, sans compte : belote classique, contrée (belote coinchée) \
            et belote marocaine, contre des bots ou avec vos amis, sur téléphone et ordinateur.",
        heading: "Belote en ligne gratuite",
        intro: "Beelot, c'est la belote en ligne gratuite : un clic sur « Jouer maintenant » et la donne commence, \
            sans inscription.",
        sections: [
            (
                "Belote, contrée et coinche",
                "Belote classique, contrée (coinche), belote marocaine, et les cousines d'ailleurs : bela, belot \
                bulgare, bazar blot, pilotta, klaverjas et jass suisse.",
            ),
            (
                "Gratuit, sans compte",
                "Les invités jouent à tous les modes. Aucun pistage, aucune mesure d'audience. Une clé d'accès garde vos \
                statistiques si vous le souhaitez.",
            ),
            (
                "Avec vos amis ou contre des bots",
                "Ouvrez une table privée et partagez son lien, rejoignez une table publique, ou affrontez des bots \
                détendus ou coriaces. Sur téléphone, tablette et ordinateur.",
            ),
        ],
        play: "Jouer maintenant",
        image_alt: "Beelot, la belote en ligne",
        games_heading: "Choisissez votre jeu",
        host_heading: "Hébergez votre propre table",
        host_text: "Beelot est un logiciel libre (AGPL-3.0) : installez-le sur votre serveur et jouez entre amis, chez vous.",
        host_link: "Guide d'hébergement",
        source_link: "Code source",
        releases_link: "Versions",
    },
    Landing {
        code: "en",
        name: "English",
        locale: "en_US",
        right_to_left: false,
        title: "Free online belote: Belote, Contrée and Coinche | Beelot",
        description: "Play belote online for free with no account: Classic Belote, Contrée (Coinche) and their cousins, \
            against bots or with friends, on your phone or computer.",
        heading: "Play belote online for free",
        intro: "Beelot is free online belote: tap \"Play now\" and the deal starts, with no sign-up.",
        sections: [
            (
                "Belote, Contrée and their cousins",
                "Classic Belote, Contrée (Coinche), Moroccan Belote, Bela, Bulgarian Belot, Bazar Blot, Pilotta, Vida, \
                Klaverjas, Klaberjass and the Swiss Jass.",
            ),
            (
                "Free, no account",
                "Guests play every mode. No tracking, no analytics. A passkey keeps your stats if you want them.",
            ),
            (
                "With friends or against bots",
                "Open a private table and share its link, join a public table, or take on relaxed or challenging bots. \
                On your phone, tablet and computer.",
            ),
        ],
        play: "Play now",
        image_alt: "Beelot, belote online",
        games_heading: "Choose your game",
        host_heading: "Run your own table",
        host_text: "Beelot is free software (AGPL-3.0): install it on your own server and play with friends at home.",
        host_link: "Hosting guide",
        source_link: "Source code",
        releases_link: "Releases",
    },
    Landing {
        code: "de",
        name: "Deutsch",
        locale: "de_CH",
        right_to_left: false,
        title: "Jass online gratis: Schieber, Coiffeur, Differenzler und Belote | Beelot",
        description: "Spiele Jass kostenlos online ohne Konto: Schieber, Coiffeur und Differenzler mit Schweizer Karten, \
            dazu Belote und Klaberjass, gegen Bots oder mit Freunden.",
        heading: "Jass und Belote online gratis spielen",
        intro: "Beelot ist kostenlos: Tippe auf „Jetzt spielen“ und die Runde beginnt, ohne Anmeldung.",
        sections: [
            (
                "Schieber, Coiffeur, Differenzler",
                "Der Schweizer Jass in drei Formen, mit Schweizer oder französischen Karten, dazu klassisches Belote, \
                Contrée, Klaberjass zu zweit und Klaverjas.",
            ),
            (
                "Kostenlos, ohne Konto",
                "Gäste spielen alle Modi. Kein Tracking, keine Analyse. Ein Passkey speichert deine Statistiken, wenn du \
                willst.",
            ),
            (
                "Mit Freunden oder gegen Bots",
                "Eröffne einen privaten Tisch und teile den Link, setz dich an einen öffentlichen Tisch oder spiele \
                gegen entspannte oder starke Bots. Auf Handy, Tablet und Computer.",
            ),
        ],
        play: "Jetzt spielen",
        image_alt: "Beelot, Jass und Belote online",
        games_heading: "Wähle dein Spiel",
        host_heading: "Eigenen Tisch hosten",
        host_text: "Beelot ist freie Software (AGPL-3.0): Installiere es auf deinem eigenen Server und spiele zu Hause mit Freunden.",
        host_link: "Hosting-Anleitung",
        source_link: "Quellcode",
        releases_link: "Versionen",
    },
    Landing {
        code: "it",
        name: "Italiano",
        locale: "it_CH",
        right_to_left: false,
        title: "Jass online gratis: Schieber, Coiffeur, Differenzler e Belote | Beelot",
        description: "Gioca a Jass online gratis senza account: Schieber, Coiffeur e Differenzler con le carte svizzere, \
            e la Belote, contro i bot o con gli amici.",
        heading: "Gioca a Jass e Belote online gratis",
        intro: "Beelot è gratuito: tocca «Gioca ora» e la partita comincia, senza registrazione.",
        sections: [
            (
                "Schieber, Coiffeur, Differenzler",
                "Il Jass svizzero in tre forme, con le carte svizzere o francesi, e anche la Belote classica, la \
                Contrée e il Klaberjass a due.",
            ),
            (
                "Gratis, senza account",
                "Gli ospiti giocano a tutte le modalità. Nessun tracciamento, nessuna analisi. Una passkey conserva le \
                tue statistiche, se vuoi.",
            ),
            (
                "Con gli amici o contro i bot",
                "Apri un tavolo privato e condividi il link, siediti a un tavolo pubblico o gioca contro bot tranquilli \
                o agguerriti. Su telefono, tablet e computer.",
            ),
        ],
        play: "Gioca ora",
        image_alt: "Beelot, Jass e Belote online",
        games_heading: "Scegli il tuo gioco",
        host_heading: "Ospita il tuo tavolo",
        host_text: "Beelot è software libero (AGPL-3.0): installalo sul tuo server e gioca con gli amici, a casa.",
        host_link: "Guida all'hosting",
        source_link: "Codice sorgente",
        releases_link: "Versioni",
    },
    Landing {
        code: "nl",
        name: "Nederlands",
        locale: "nl_NL",
        right_to_left: false,
        title: "Belote online gratis: belote en klaverjassen | Beelot",
        description: "Speel gratis belote online zonder account: klassieke belote, contrée en klaverjassen met \
            Amsterdamse of Rotterdamse regels, tegen bots of met vrienden.",
        heading: "Gratis belote online spelen",
        intro: "Beelot is gratis belote online: tik op „Nu spelen” en het delen begint, zonder inschrijving.",
        sections: [
            (
                "Belote en klaverjassen",
                "Klassieke belote, contrée, klaverjas (Amsterdams of Rotterdams) en klaberjas met z'n tweeën, en ook \
                bela, Bulgaarse belot en Zwitserse jass.",
            ),
            (
                "Gratis, zonder account",
                "Gasten spelen alle spelvormen. Geen tracking, geen analytics. Een passkey bewaart je statistieken als je \
                dat wilt.",
            ),
            (
                "Met vrienden of tegen bots",
                "Open een privétafel en deel de link, schuif aan bij een openbare tafel of speel tegen ontspannen of \
                uitdagende bots. Op telefoon, tablet en computer.",
            ),
        ],
        play: "Nu spelen",
        image_alt: "Beelot, belote online",
        games_heading: "Kies je spel",
        host_heading: "Host je eigen tafel",
        host_text: "Beelot is vrije software (AGPL-3.0): installeer het op je eigen server en speel thuis met vrienden.",
        host_link: "Hostinggids",
        source_link: "Broncode",
        releases_link: "Versies",
    },
    Landing {
        code: "hr",
        name: "Hrvatski",
        locale: "hr_HR",
        right_to_left: false,
        title: "Bela online besplatno: igraj belu bez registracije | Beelot",
        description: "Igraj belu online besplatno, bez računa: bela, klasični belot i contrée, protiv botova ili s \
            prijateljima, na mobitelu i računalu.",
        heading: "Igraj belu online besplatno",
        intro: "Beelot je besplatna bela online: dodirni „Igraj odmah” i dijeljenje počinje, bez registracije.",
        sections: [
            (
                "Bela i njezini rođaci",
                "Bela kakvu igraju u Hrvatskoj, Bosni i Srbiji, klasični belot, contrée, bugarski belot i švicarski \
                jass.",
            ),
            (
                "Besplatno, bez računa",
                "Gosti igraju sve načine igre. Bez praćenja, bez analitike. Pristupni ključ (passkey) čuva tvoju \
                statistiku ako to želiš.",
            ),
            (
                "S prijateljima ili protiv botova",
                "Otvori privatni stol i podijeli poveznicu, sjedni za javni stol ili igraj protiv opuštenih ili \
                zahtjevnih botova. Na mobitelu, tabletu i računalu.",
            ),
        ],
        play: "Igraj odmah",
        image_alt: "Beelot, bela online",
        games_heading: "Odaberi igru",
        host_heading: "Pokreni vlastiti stol",
        host_text: "Beelot je slobodan softver (AGPL-3.0): instaliraj ga na svoj poslužitelj i igraj s prijateljima kod kuće.",
        host_link: "Vodič za poslužitelj",
        source_link: "Izvorni kod",
        releases_link: "Izdanja",
    },
    Landing {
        code: "bg",
        name: "Български",
        locale: "bg_BG",
        right_to_left: false,
        title: "Белот онлайн безплатно: играйте белот без регистрация | Beelot",
        description: "Играйте белот онлайн безплатно, без акаунт: български белот, класически белот и контре, срещу \
            ботове или с приятели, на телефон и компютър.",
        heading: "Белот онлайн безплатно",
        intro: "Beelot е безплатен белот онлайн: докоснете „Играйте сега“ и раздаването започва, без регистрация.",
        sections: [
            (
                "Български белот и още игри",
                "Български белот, класически белот, контре, хърватската бела, арменският базар блот и швейцарският \
                джас.",
            ),
            (
                "Безплатно, без акаунт",
                "Гостите играят всички режими. Без проследяване, без анализи. Ключ за достъп (passkey) пази \
                статистиката ви, ако желаете.",
            ),
            (
                "С приятели или срещу ботове",
                "Отворете частна маса и споделете връзката, седнете на публична маса или играйте срещу спокойни или \
                силни ботове. На телефон, таблет и компютър.",
            ),
        ],
        play: "Играйте сега",
        image_alt: "Beelot, белот онлайн",
        games_heading: "Изберете игра",
        host_heading: "Хоствайте собствена маса",
        host_text: "Beelot е свободен софтуер (AGPL-3.0): инсталирайте го на собствен сървър и играйте с приятели у дома.",
        host_link: "Ръководство за хостинг",
        source_link: "Изходен код",
        releases_link: "Версии",
    },
    Landing {
        code: "hy",
        name: "Հայերեն",
        locale: "hy_AM",
        right_to_left: false,
        title: "Բազար բլոտ առցանց անվճար | Beelot",
        description: "Խաղացեք բազար բլոտ առցանց անվճար, առանց հաշվի՝ բոտերի դեմ կամ ընկերների հետ, հեռախոսով և \
            համակարգչով։",
        heading: "Բազար բլոտ առցանց անվճար",
        intro: "Beelot-ը անվճար բլոտ է առցանց․ սեղմեք «Խաղալ հիմա», և բաժանումը սկսվում է՝ առանց գրանցման։",
        sections: [
            (
                "Բազար բլոտ և այլ խաղեր",
                "Հայկական բազար բլոտ, դասական բլոտ, կոնտրե, բուլղարական բլոտ և շվեյցարական յաս։",
            ),
            (
                "Անվճար, առանց հաշվի",
                "Հյուրերը խաղում են բոլոր ռեժիմները։ Ոչ մի հետևում, ոչ մի վերլուծություն։ Մուտքի բանալին (passkey) \
                պահում է ձեր վիճակագրությունը, եթե ցանկանում եք։",
            ),
            (
                "Ընկերների հետ կամ բոտերի դեմ",
                "Բացեք մասնավոր սեղան և կիսվեք հղումով, նստեք հանրային սեղանի շուրջ կամ խաղացեք հանգիստ կամ ուժեղ \
                բոտերի դեմ։ Հեռախոսով, պլանշետով և համակարգչով։",
            ),
        ],
        play: "Խաղալ հիմա",
        image_alt: "Beelot, բլոտ առցանց",
        games_heading: "Ընտրեք խաղը",
        host_heading: "Հոսթացրեք ձեր սեղանը",
        host_text: "Beelot-ը ազատ ծրագիր է (AGPL-3.0)։ Տեղադրեք այն ձեր սերվերին և խաղացեք ընկերների հետ տանը։",
        host_link: "Հոսթինգի ուղեցույց",
        source_link: "Նախնական կոդ",
        releases_link: "Թողարկումներ",
    },
    Landing {
        code: "el",
        name: "Ελληνικά",
        locale: "el_GR",
        right_to_left: false,
        title: "Πιλόττα και Βίδα online δωρεάν | Beelot",
        description: "Παίξε Πιλόττα, Βίδα και Μπελότ online δωρεάν, χωρίς λογαριασμό, με bots ή με φίλους, σε κινητό \
            και υπολογιστή.",
        heading: "Πιλόττα και Βίδα online δωρεάν",
        intro: "Το Beelot είναι δωρεάν: πάτα «Παίξε τώρα» και το μοίρασμα ξεκινά, χωρίς εγγραφή.",
        sections: [
            (
                "Πιλόττα, Βίδα και Μπελότ",
                "Η κυπριακή Πιλόττα, η ελληνική Βίδα, η κλασική Μπελότ, η Contrée και τα ξαδέρφια τους από άλλες \
                χώρες.",
            ),
            (
                "Δωρεάν, χωρίς λογαριασμό",
                "Οι επισκέπτες παίζουν όλα τα παιχνίδια. Καμία παρακολούθηση, καμία ανάλυση. Ένα κλειδί πρόσβασης \
                (passkey) κρατά τα στατιστικά σου, αν το θέλεις.",
            ),
            (
                "Με φίλους ή με bots",
                "Άνοιξε ιδιωτικό τραπέζι και μοιράσου τον σύνδεσμο, κάτσε σε δημόσιο τραπέζι ή παίξε με χαλαρά ή \
                δύσκολα bots. Σε κινητό, tablet και υπολογιστή.",
            ),
        ],
        play: "Παίξε τώρα",
        image_alt: "Beelot, Πιλόττα και Βίδα online",
        games_heading: "Επίλεξε το παιχνίδι σου",
        host_heading: "Φιλοξένησε το δικό σου τραπέζι",
        host_text: "Το Beelot είναι ελεύθερο λογισμικό (AGPL-3.0): εγκατάστησέ το στον δικό σου server και παίξε με φίλους στο σπίτι.",
        host_link: "Οδηγός φιλοξενίας",
        source_link: "Πηγαίος κώδικας",
        releases_link: "Εκδόσεις",
    },
    Landing {
        code: "ar",
        name: "العربية",
        locale: "ar_MA",
        right_to_left: true,
        title: "البلوت المغربية أونلاين مجانًا | Beelot",
        description: "العب البلوت أونلاين مجانًا وبدون حساب: البلوت المغربية والبلوت الكلاسيكية والكونتريه، ضد البوتات \
            أو مع أصدقائك، على الهاتف والحاسوب.",
        heading: "العب البلوت المغربية أونلاين مجانًا",
        intro: "Beelot بلوت مجانية على الإنترنت: اضغط «العب الآن» ويبدأ التوزيع، بلا تسجيل.",
        sections: [
            (
                "البلوت المغربية وأخواتها",
                "البلوت المغربية، والبلوت الكلاسيكية، والكونتريه، وألعاب قريبة منها من بلدان أخرى.",
            ),
            (
                "مجانًا وبلا حساب",
                "يلعب الضيوف كل الأنماط. لا تتبّع ولا تحليلات. مفتاح المرور (passkey) يحفظ إحصاءاتك إن أردت.",
            ),
            (
                "مع أصدقائك أو ضد البوتات",
                "افتح طاولة خاصة وشارك رابطها، أو اجلس إلى طاولة عامة، أو العب ضد بوتات هادئة أو قوية. على الهاتف \
                واللوحي والحاسوب.",
            ),
        ],
        play: "العب الآن",
        image_alt: "Beelot، البلوت أونلاين",
        games_heading: "اختر لعبتك",
        host_heading: "استضف طاولتك الخاصة",
        host_text: "Beelot برنامج حر (AGPL-3.0): ثبّته على خادمك والعب مع أصدقائك في المنزل.",
        host_link: "دليل الاستضافة",
        source_link: "الشيفرة المصدرية",
        releases_link: "الإصدارات",
    },
];

pub fn routes() -> Router<AppState> {
    let mut router = Router::new()
        .route("/sitemap.xml", get(sitemap))
        .route("/robots.txt", get(robots));
    for landing in &LANDINGS {
        router = router.route(
            &format!("/{}", landing.code),
            get(
                move |State(state): State<AppState>, headers: HeaderMap| async move {
                    state.measurement.record_landing_view(
                        crate::measurement::landing_label(landing.code),
                        &headers,
                    );
                    html_response(page(landing, &state.config.public_url))
                },
            ),
        );
    }
    router
}

fn html_response(html: String) -> Response {
    ([(header::CONTENT_TYPE, "text/html; charset=utf-8")], html).into_response()
}

/// Text as the content of an element or an attribute.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The site's origin, without a trailing slash, escaped.
fn origin(public_url: &str) -> String {
    escape(public_url.trim_end_matches('/'))
}

/// The `hreflang` links to every page, the page itself included, and the default one.
fn alternates(origin: &str) -> String {
    let mut html = String::new();
    for other in &LANDINGS {
        html.push_str(&format!(
            "    <link rel=\"alternate\" hreflang=\"{code}\" href=\"{origin}/{code}\">\n",
            code = other.code
        ));
    }
    html.push_str(&format!(
        "    <link rel=\"alternate\" hreflang=\"x-default\" href=\"{origin}/{DEFAULT_CODE}\">\n"
    ));
    html
}

/// The landing page of a language, for the site at `public_url`.
fn page(landing: &Landing, public_url: &str) -> String {
    let origin = origin(public_url);
    let code = landing.code;
    let url = format!("{origin}/{code}");
    let title = escape(landing.title);
    let description = escape(landing.description);
    let direction = if landing.right_to_left { "rtl" } else { "ltr" };
    let mut html = format!(
        "<!doctype html>\n<html lang=\"{code}\" dir=\"{direction}\">\n<head>\n    <meta charset=\"UTF-8\">\n    \
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n    \
         <title>{title}</title>\n    <meta name=\"description\" content=\"{description}\">\n    \
         <link rel=\"canonical\" href=\"{url}\">\n"
    );
    html.push_str(&alternates(&origin));
    let properties = [
        ("og:type", "website".to_owned()),
        ("og:site_name", "Beelot".to_owned()),
        ("og:title", title.clone()),
        ("og:description", description.clone()),
        ("og:url", url.clone()),
        ("og:locale", landing.locale.to_owned()),
        ("og:image", format!("{origin}/og-image.png")),
        ("og:image:width", "1200".to_owned()),
        ("og:image:height", "630".to_owned()),
        ("og:image:alt", escape(landing.image_alt)),
    ];
    for (property, content) in properties {
        html.push_str(&format!(
            "    <meta property=\"{property}\" content=\"{content}\">\n"
        ));
    }
    html.push_str(&format!(
        "    <meta name=\"twitter:card\" content=\"summary_large_image\">\n    \
         <meta name=\"twitter:title\" content=\"{title}\">\n    \
         <meta name=\"twitter:description\" content=\"{description}\">\n    \
         <link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\">\n    \
         <link rel=\"stylesheet\" href=\"/landing.css\">\n    \
         <meta name=\"theme-color\" content=\"#0e4f41\">\n    \
         <meta name=\"color-scheme\" content=\"dark\">\n</head>\n<body>\n<main>\n    \
         <img class=\"logo\" src=\"/favicon.svg\" alt=\"\" width=\"72\" height=\"72\">\n    \
         <p class=\"brand\">Beelot</p>\n    <h1>{heading}</h1>\n    <p class=\"intro\">{intro}</p>\n    \
         <p><a class=\"play\" href=\"/play/bot?lang={code}\">{play}</a></p>\n",
        heading = escape(landing.heading),
        intro = escape(landing.intro),
        play = escape(landing.play),
    ));
    for (heading, text) in landing.sections {
        html.push_str(&format!(
            "    <section>\n        <h2>{}</h2>\n        <p>{}</p>\n    </section>\n",
            escape(heading),
            escape(text)
        ));
    }
    html.push_str(&format!(
        "    <section>\n        <h2>{}</h2>\n        <ul class=\"games\">\n",
        escape(landing.games_heading)
    ));
    for game in GAMES {
        html.push_str(&format!("            <li>{}</li>\n", escape(game)));
    }
    html.push_str(&format!(
        "        </ul>\n    </section>\n    <section>\n        <h2>{heading}</h2>\n        <p>{text}</p>\n        \
         <p><a href=\"{guide}\">{link}</a></p>\n    </section>\n",
        heading = escape(landing.host_heading),
        text = escape(landing.host_text),
        guide = HOSTING_GUIDE,
        link = escape(landing.host_link),
    ));
    html.push_str("</main>\n<footer>\n    <nav>\n");
    for other in &LANDINGS {
        html.push_str(&format!(
            "        <a href=\"/{other_code}\" hreflang=\"{other_code}\" lang=\"{other_code}\">{name}</a>\n",
            other_code = other.code,
            name = escape(other.name),
        ));
    }
    html.push_str(&format!(
        "        <a href=\"{REPOSITORY}\">{source}</a>\n        <a href=\"{REPOSITORY}/releases\">{releases}</a>\n",
        source = escape(landing.source_link),
        releases = escape(landing.releases_link),
    ));
    html.push_str("    </nav>\n</footer>\n</body>\n</html>\n");
    html
}

/// The sitemap: every landing page with its alternates.
fn sitemap_xml(public_url: &str) -> String {
    let origin = origin(public_url);
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n",
    );
    for landing in &LANDINGS {
        xml.push_str(&format!(
            "  <url>\n    <loc>{origin}/{}</loc>\n",
            landing.code
        ));
        for other in &LANDINGS {
            xml.push_str(&format!(
                "    <xhtml:link rel=\"alternate\" hreflang=\"{code}\" href=\"{origin}/{code}\"/>\n",
                code = other.code
            ));
        }
        xml.push_str(&format!(
            "    <xhtml:link rel=\"alternate\" hreflang=\"x-default\" href=\"{origin}/{DEFAULT_CODE}\"/>\n  </url>\n"
        ));
    }
    xml.push_str("</urlset>\n");
    xml
}

async fn sitemap(State(state): State<AppState>) -> Response {
    (
        [(header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        sitemap_xml(&state.config.public_url),
    )
        .into_response()
}

/// Everything but the API may be crawled; the sitemap lists the landing pages.
fn robots_txt(public_url: &str) -> String {
    format!(
        "User-agent: *\nDisallow: /api/\n\nSitemap: {}/sitemap.xml\n",
        public_url.trim_end_matches('/')
    )
}

async fn robots(State(state): State<AppState>) -> Response {
    (
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        robots_txt(&state.config.public_url),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    const ORIGIN: &str = "https://beelot.example";

    /// The app's languages, read from `LANGUAGES` in the frontend, so that a new language of the app needs its page.
    fn app_languages() -> Vec<String> {
        let source = include_str!("../../web/src/lib/i18n/i18n.svelte.ts");
        let start = source
            .find("export const LANGUAGES")
            .expect("LANGUAGES is exported");
        let list = &source[start..];
        let list = &list[list.find("= [").unwrap() + 3..];
        let list = &list[..list.find(']').unwrap()];
        list.split(',')
            .map(|code| code.trim().trim_matches('"').to_owned())
            .filter(|code| !code.is_empty())
            .collect()
    }

    fn landing(code: &str) -> &'static Landing {
        LANDINGS
            .iter()
            .find(|landing| landing.code == code)
            .unwrap()
    }

    /// The `hreflang` → `href` pairs of a page's `<link rel="alternate">`.
    fn alternates_of(html: &str) -> BTreeMap<String, String> {
        html.lines()
            .filter(|line| line.contains("<link rel=\"alternate\""))
            .map(|line| (attribute(line, "hreflang"), attribute(line, "href")))
            .collect()
    }

    fn attribute(line: &str, name: &str) -> String {
        let start = line.find(&format!("{name}=\"")).unwrap() + name.len() + 2;
        let end = start + line[start..].find('"').unwrap();
        line[start..end].to_owned()
    }

    #[test]
    fn every_language_of_the_app_has_its_page() {
        let languages = app_languages();
        assert_eq!(languages.len(), 10, "{languages:?}");
        let pages: BTreeSet<&str> = LANDINGS.iter().map(|landing| landing.code).collect();
        assert_eq!(pages.len(), LANDINGS.len(), "one page per language");
        for language in &languages {
            assert!(pages.contains(language.as_str()), "{language} has no page");
        }
        assert_eq!(
            pages.len(),
            languages.len(),
            "no page for a language the app lacks"
        );
    }

    #[test]
    fn the_hreflang_links_are_absolute_complete_and_reciprocal() {
        let links: BTreeMap<&str, BTreeMap<String, String>> = LANDINGS
            .iter()
            .map(|landing| (landing.code, alternates_of(&page(landing, ORIGIN))))
            .collect();
        for (code, alternates) in &links {
            let own = format!("{ORIGIN}/{code}");
            assert_eq!(alternates.get(*code), Some(&own), "{code} lists itself");
            assert_eq!(
                alternates.get("x-default").map(String::as_str),
                Some(format!("{ORIGIN}/{DEFAULT_CODE}").as_str()),
                "{code}"
            );
            for (hreflang, href) in alternates {
                assert!(href.starts_with(ORIGIN), "{code}: {href} is absolute");
                if hreflang == "x-default" {
                    continue;
                }
                let target = href.trim_start_matches(&format!("{ORIGIN}/"));
                assert_eq!(target, hreflang, "{code}: {hreflang} leads to its own page");
                assert_eq!(
                    links[target].get(*code),
                    Some(&own),
                    "{target} links back to {code}"
                );
            }
            assert_eq!(alternates.len(), LANDINGS.len() + 1, "{code}");
        }
    }

    #[test]
    fn a_page_has_no_script_and_no_inline_style() {
        for landing in &LANDINGS {
            let html = page(landing, ORIGIN);
            for forbidden in ["<script", "<style", " style=", "javascript:"] {
                assert!(!html.contains(forbidden), "{}: {forbidden}", landing.code);
            }
        }
    }

    #[test]
    fn a_page_says_what_it_is_in_its_language_and_plays_in_it() {
        let html = page(landing("nl"), ORIGIN);
        for expected in [
            "<html lang=\"nl\" dir=\"ltr\">",
            "<title>Belote online gratis: belote en klaverjassen | Beelot</title>",
            "<meta name=\"description\" content=\"Speel gratis belote online",
            "<link rel=\"canonical\" href=\"https://beelot.example/nl\">",
            "<meta property=\"og:url\" content=\"https://beelot.example/nl\">",
            "<meta property=\"og:locale\" content=\"nl_NL\">",
            "<meta property=\"og:image\" content=\"https://beelot.example/og-image.png\">",
            "<meta name=\"twitter:card\" content=\"summary_large_image\">",
            "<link rel=\"stylesheet\" href=\"/landing.css\">",
            "<h1>Gratis belote online spelen</h1>",
            "<a class=\"play\" href=\"/play/bot?lang=nl\">Nu spelen</a>",
        ] {
            assert!(html.contains(expected), "{expected}");
        }
        assert_eq!(
            html.matches("<h2>").count(),
            5,
            "three sections, the games and the hosting band"
        );
        assert!(page(landing("ar"), ORIGIN).contains("<html lang=\"ar\" dir=\"rtl\">"));
    }

    #[test]
    fn every_page_has_its_play_link_and_a_complete_head() {
        for landing in &LANDINGS {
            let html = page(landing, ORIGIN);
            let code = landing.code;
            assert!(
                html.contains(&format!("href=\"/play/bot?lang={code}\"")),
                "{code}"
            );
            for property in [
                "og:title",
                "og:description",
                "og:url",
                "og:image",
                "og:locale",
            ] {
                assert!(
                    html.contains(&format!("property=\"{property}\"")),
                    "{code}: {property}"
                );
            }
            assert!(landing.title.contains("Beelot"), "{code}");
            assert!(landing.description.len() > 60, "{code}");
        }
    }

    #[test]
    fn a_trailing_slash_of_the_public_url_is_dropped() {
        let html = page(landing("fr"), "https://beelot.example/");
        assert!(html.contains("href=\"https://beelot.example/fr\""));
        assert!(!html.contains("example//"));
    }

    #[test]
    fn the_sitemap_lists_every_page_with_its_alternates() {
        let xml = sitemap_xml(ORIGIN);
        for landing in &LANDINGS {
            assert!(
                xml.contains(&format!("<loc>{ORIGIN}/{}</loc>", landing.code)),
                "{}",
                landing.code
            );
        }
        assert_eq!(xml.matches("<url>").count(), LANDINGS.len());
        assert_eq!(
            xml.matches("<xhtml:link").count(),
            LANDINGS.len() * (LANDINGS.len() + 1)
        );
    }

    #[test]
    fn robots_names_the_sitemap() {
        assert_eq!(
            robots_txt("https://beelot.example/"),
            "User-agent: *\nDisallow: /api/\n\nSitemap: https://beelot.example/sitemap.xml\n"
        );
    }

    #[test]
    fn every_page_lists_the_games_and_the_hosting_band() {
        for landing in &LANDINGS {
            let html = page(landing, ORIGIN);
            let items = html.matches("<li>").count();
            assert_eq!(items, GAMES.len(), "{}", landing.code);
            for game in GAMES {
                assert!(html.contains(&format!("<li>{game}</li>")), "{game}");
            }
            assert!(html.contains(&format!("<h2>{}</h2>", escape(landing.games_heading))));
            assert!(
                html.contains(&format!("<a href=\"{HOSTING_GUIDE}\">")),
                "{}",
                landing.code
            );
        }
    }

    #[test]
    fn the_footer_links_the_source_and_the_releases() {
        for landing in &LANDINGS {
            let html = page(landing, ORIGIN);
            assert!(html.contains(&format!("<a href=\"{REPOSITORY}\">")));
            assert!(html.contains(&format!("<a href=\"{REPOSITORY}/releases\">")));
            assert!(!html.contains("<script"), "{}", landing.code);
            assert!(!html.contains("style=\""), "{}", landing.code);
        }
    }

    #[test]
    fn text_cannot_break_out_of_an_attribute() {
        assert_eq!(escape("a\"><b>&"), "a&quot;&gt;&lt;b&gt;&amp;");
        assert_eq!(
            origin("https://x.example/\"><script>"),
            "https://x.example/&quot;&gt;&lt;script&gt;"
        );
    }
}
