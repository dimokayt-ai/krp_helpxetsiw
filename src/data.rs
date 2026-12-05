//! Метаданные приложения: фракции, вкладки, статьи и палитра.

use eframe::egui::Color32;

pub const APP_NAME: &str = "krp_helpxetsiw";
pub const APP_VERSION: &str = "1.0.0";
pub const APP_TITLE: &str = "krp_helpxetsiw — RP helper";
pub const DATA_VERSION: u32 = 28;
pub const CHAT_SCAN: u16 = 53;
pub const SEND_DELAY_MS: u64 = 150;
pub const COOLDOWN_MS: u64 = 1500;

pub struct SectionMeta {
    pub key: &'static str,
    pub tab: &'static str,
    pub group: &'static str,
}

pub const SECTIONS: &[SectionMeta] = &[
    SectionMeta { key: "dps_proc",     tab: "Процедуры",            group: "F1 – F8" },
    SectionMeta { key: "dps_move",     tab: "Движение",              group: "Alt + 1–0" },
    SectionMeta { key: "dps_docs",     tab: "Документы / ТС",        group: "Ctrl + 1–0" },
    SectionMeta { key: "dps_park",     tab: "Стоянка / ДТП",          group: "Ctrl + Shift + 1–0" },
    SectionMeta { key: "dps_uk",       tab: "УК РФ",                  group: "Ctrl + Alt + 1–0" },
    SectionMeta { key: "dps_arrest",   tab: "Задержание",             group: "Ctrl + F1–F2" },
    SectionMeta { key: "pps_proc",     tab: "Процедуры",              group: "F1 – F8" },
    SectionMeta { key: "pps_koap1",    tab: "КоАП: Порядок",          group: "Alt + 1–0" },
    SectionMeta { key: "pps_koap2",    tab: "КоАП: Прочее",           group: "Ctrl + 1–0" },
    SectionMeta { key: "pps_uk1",      tab: "УК РФ I",                group: "Ctrl + Shift + 1–0" },
    SectionMeta { key: "pps_uk2",      tab: "УК РФ II",               group: "Ctrl + Alt + 1–0" },
    SectionMeta { key: "pps_detain",   tab: "Задержание",             group: "Ctrl + F1–F2" },
    SectionMeta { key: "opg",          tab: "Отыгровки ОПГ",          group: "F1 – F6" },
    SectionMeta { key: "fsb",          tab: "Процедуры ФСБ",          group: "Ctrl + Shift + 1–0" },
    SectionMeta { key: "sk_proc",      tab: "Процедуры",              group: "F1 – F8" },
    SectionMeta { key: "sk_act",       tab: "Следственные действия",  group: "Alt + 1–0" },
    SectionMeta { key: "sk_rights",    tab: "Права и меры",           group: "Ctrl + 1–0" },
    SectionMeta { key: "sk_uk",        tab: "УК РФ",                  group: "Ctrl + Shift + 1–0" },
    SectionMeta { key: "usb_mvd_proc", tab: "Процедуры",              group: "F1 – F8" },
    SectionMeta { key: "usb_mvd_arrest", tab: "Задержание",           group: "Alt + 1–0" },
    SectionMeta { key: "usb_mvd_uk",   tab: "УК РФ",                  group: "Ctrl + 1–0" },
    SectionMeta { key: "usb_mvd_disc", tab: "Дисциплинарные",         group: "Ctrl + Shift + 1–0" },
    SectionMeta { key: "usb_fsb_proc", tab: "Процедуры",              group: "F1 – F8" },
    SectionMeta { key: "usb_fsb_arrest", tab: "Задержание",           group: "Alt + 1–0" },
    SectionMeta { key: "usb_fsb_uk",   tab: "УК РФ",                  group: "Ctrl + 1–0" },
    SectionMeta { key: "usb_fsb_disc", tab: "Дисциплинарные",         group: "Ctrl + Shift + 1–0" },
];

pub fn section(key: &str) -> Option<&'static SectionMeta> {
    SECTIONS.iter().find(|s| s.key == key)
}

pub struct Faction {
    pub id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub sections: &'static [&'static str],
    pub rank_label: &'static str,
    pub name_label: &'static str,
    pub rank_default: &'static str,
    pub name_default: &'static str,
    pub megaphone: Option<&'static str>,
    pub accent: Color32,
}

const DPS_SECTIONS: &[&str] = &["dps_proc", "dps_move", "dps_docs", "dps_park", "dps_uk", "dps_arrest"];
const PPS_SECTIONS: &[&str] = &["pps_proc", "pps_koap1", "pps_koap2", "pps_uk1", "pps_uk2", "pps_detain"];
const OPG_SECTIONS: &[&str] = &["opg"];
const FSB_SECTIONS: &[&str] = &["fsb"];
const SK_SECTIONS: &[&str] = &["sk_proc", "sk_act", "sk_rights", "sk_uk"];
const USBM_SECTIONS: &[&str] = &["usb_mvd_proc", "usb_mvd_arrest", "usb_mvd_uk", "usb_mvd_disc"];
const USBF_SECTIONS: &[&str] = &["usb_fsb_proc", "usb_fsb_arrest", "usb_fsb_uk", "usb_fsb_disc"];

pub const FACTIONS: &[Faction] = &[
    Faction { id: "dps",  title: "ДПС",      subtitle: "Госавтоинспекция", sections: DPS_SECTIONS,
              rank_label: "Ваше звание:", name_label: "Ваша фамилия:", rank_default: "Лейтенант",
              name_default: "Иванов", megaphone: Some("megaphone_dps"), accent: Color32::from_rgb(10, 132, 255) },
    Faction { id: "pps",  title: "ППС",      subtitle: "Патрульно-постовая служба", sections: PPS_SECTIONS,
              rank_label: "Ваше звание:", name_label: "Ваша фамилия:", rank_default: "Сержант",
              name_default: "Петров", megaphone: Some("megaphone_pps"), accent: Color32::from_rgb(10, 132, 255) },
    Faction { id: "opg",  title: "ОПГ",      subtitle: "Организованная группа", sections: OPG_SECTIONS,
              rank_label: "Ваша роль:", name_label: "Ваше прозвище:", rank_default: "Бригадир",
              name_default: "Сава", megaphone: None, accent: Color32::from_rgb(255, 69, 58) },
    Faction { id: "fsb",  title: "ФСБ",      subtitle: "Федеральная служба безопасности", sections: FSB_SECTIONS,
              rank_label: "Ваше звание:", name_label: "Ваша фамилия:", rank_default: "Майор",
              name_default: "Смирнов", megaphone: None, accent: Color32::from_rgb(142, 142, 147) },
    Faction { id: "sk",   title: "СК",       subtitle: "Следственный комитет", sections: SK_SECTIONS,
              rank_label: "Ваше звание:", name_label: "Ваша фамилия:", rank_default: "Следователь",
              name_default: "Соколов", megaphone: None, accent: Color32::from_rgb(191, 90, 242) },
    Faction { id: "usbm", title: "УСБ МВД", subtitle: "Собственная безопасность МВД", sections: USBM_SECTIONS,
              rank_label: "Ваше звание:", name_label: "Ваша фамилия:", rank_default: "Капитан",
              name_default: "Громов", megaphone: None, accent: Color32::from_rgb(48, 209, 88) },
    Faction { id: "usbf", title: "УСБ ФСБ", subtitle: "Собственная безопасность ФСБ", sections: USBF_SECTIONS,
              rank_label: "Ваше звание:", name_label: "Ваша фамилия:", rank_default: "Майор",
              name_default: "Волков", megaphone: None, accent: Color32::from_rgb(100, 210, 255) },
];

/// Короткая подпись горячей клавиши для бейджа и оверлея.
pub fn pretty_key(hotkey: &str) -> String {
    let short = |p: &str| match p {
        "ctrl" => "⌃".to_string(),
        "shift" => "⇧".to_string(),
        "alt" => "⌥".to_string(),
        other => other.to_uppercase(),
    };
    hotkey.to_lowercase().replace(' ', "").split('+').map(short).collect::<Vec<_>>().join("+")
}

/// Статьи для окна «Шпаргалка».
pub const ARTICLE_TABS: &[(&str, &[(&str, &str)])] = &[
    ("КоАП: Люди", &[
        ("Ст. 20.1", "Мелкое хулиганство (мат, оскорбительное приставание, порча имущества)."),
        ("Ст. 20.20", "Распитие алкогольной продукции в запрещённых (общественных) местах."),
        ("Ст. 20.21", "Появление в общественных местах в состоянии опьянения, оскорбляющем человеческое достоинство."),
        ("Ст. 19.3", "Неповиновение законному распоряжению или требованию сотрудника полиции/ФСБ."),
        ("Ст. 19.15", "Проживание по месту жительства без документа, удостоверяющего личность (без паспорта)."),
        ("Ст. 7.27", "Мелкое хищение чужого имущества путём кражи или мошенничества (до 2500 руб.)."),
        ("Ст. 6.8", "Незаконный оборот наркотических средств (без цели сбыта, малые объёмы)."),
    ]),
    ("КоАП: Авто", &[
        ("Ст. 12.1", "Управление ТС, не зарегистрированным в установленном порядке."),
        ("Ст. 12.2", "Управление ТС без номеров, а также с видоизменёнными или скрытыми номерами."),
        ("Ст. 12.3", "Управление ТС водителем, не имеющим при себе документов (права, СТС)."),
        ("Ст. 12.5", "Управление ТС при наличии неисправностей. Тонировка не по ГОСТу (ч. 3.1)."),
        ("Ст. 12.7", "Управление ТС водителем, не имеющим права управления ТС."),
        ("Ст. 12.8", "Управление ТС водителем, находящимся в состоянии опьянения."),
        ("Ст. 12.15", "Выезд на полосу встречного движения."),
        ("Ст. 12.19", "Нарушение правил остановки или стоянки ТС."),
        ("Ст. 12.25", "Невыполнение требования о предоставлении ТС или об остановке ТС."),
        ("Ст. 12.26", "Невыполнение водителем требования о прохождении медицинского освидетельствования."),
    ]),
    ("УК РФ: Люди", &[
        ("Ст. 105", "Убийство, то есть умышленное причинение смерти другому человеку."),
        ("Ст. 111", "Умышленное причинение тяжкого вреда здоровью."),
        ("Ст. 112", "Умышленное причинение средней тяжести вреда здоровью."),
        ("Ст. 115", "Умышленное причинение лёгкого вреда здоровью."),
        ("Ст. 158", "Кража, то есть тайное хищение чужого имущества."),
        ("Ст. 161", "Грабёж, то есть открытое хищение чужого имущества."),
        ("Ст. 162", "Разбой (нападение в целях хищения чужого имущества с применением насилия)."),
        ("Ст. 222", "Незаконные приобретение, передача, сбыт, хранение, перевозка или ношение оружия."),
        ("Ст. 228", "Незаконные приобретение, хранение, перевозка наркотических средств в значительном размере."),
        ("Ст. 318", "Применение насилия в отношении представителя власти."),
        ("Ст. 319", "Публичное оскорбление представителя власти при исполнении."),
    ]),
    ("УК РФ: Авто", &[
        ("Ст. 166", "Неправомерное завладение автомобилем без цели хищения (угон)."),
        ("Ст. 264", "Нарушение ПДД, повлекшее по неосторожности тяжкий вред здоровью или смерть человека."),
        ("Ст. 264.1", "Управление ТС в состоянии опьянения лицом, уже подвергнутым административному наказанию за пьяную езду."),
        ("Ст. 327", "Подделка, изготовление или оборот поддельных документов (например, поддельные права или номера ТС)."),
    ]),
];
