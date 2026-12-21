use crate::frameworks::DataFn;
use crate::objc;
use crate::objc::msg;
use crate::objc::Id;
use crate::HostFn;
use crate::Machine;
use appemulon_cpu::GuestPtr;

fn locale_get_system(m: &mut Machine) {
    let cls = objc::class_named(m, "NSLocale");
    let r = msg(m, cls, "systemLocale", &[]);
    m.ret_u32(r);
}

fn locale_create_copy(m: &mut Machine) {
    let (_alloc, l): (u32, Id) = m.args();
    let r = if l == 0 { 0 } else { objc::retain(m, l) };
    m.ret_u32(r);
}

fn locale_copy_current(m: &mut Machine) {
    let cls = objc::class_named(m, "NSLocale");
    let l = msg(m, cls, "currentLocale", &[]);
    let r = objc::retain(m, l);
    m.ret_u32(r);
}

fn locale_copy_preferred_languages(m: &mut Machine) {
    let cls = objc::class_named(m, "NSLocale");
    let a = msg(m, cls, "preferredLanguages", &[]);
    let r = objc::retain(m, a);
    m.ret_u32(r);
}

fn locale_copy_available_identifiers(m: &mut Machine) {
    let r = crate::foundation::locale::available_identifiers(m);
    m.ret_u32(r);
}

fn locale_get_value(m: &mut Machine) {
    let (locale, key): (Id, Id) = m.args();
    let r = msg(m, locale, "objectForKey:", &[key]);
    m.ret_u32(r);
}

fn locale_get_identifier(m: &mut Machine) {
    let (locale,): (Id,) = m.args();
    let r = msg(m, locale, "localeIdentifier", &[]);
    m.ret_u32(r);
}

fn locale_country_code(m: &mut Machine) -> GuestPtr {
    let o = crate::foundation::string::get_or_constant(m, "kCFLocaleCountryCodeKey");
    let c = m.alloc_static(4);
    m.mem_mut().write_u32(c, o);
    c
}

fn locale_language_code(m: &mut Machine) -> GuestPtr {
    let o = crate::foundation::string::get_or_constant(m, "kCFLocaleLanguageCodeKey");
    let c = m.alloc_static(4);
    m.mem_mut().write_u32(c, o);
    c
}

fn locale_identifier(m: &mut Machine) -> GuestPtr {
    let o = crate::foundation::string::get_or_constant(m, "kCFLocaleIdentifierKey");
    let c = m.alloc_static(4);
    m.mem_mut().write_u32(c, o);
    c
}

fn locale_currency_code(m: &mut Machine) -> GuestPtr {
    let o = crate::foundation::string::get_or_constant(m, "currency");
    let c = m.alloc_static(4);
    m.mem_mut().write_u32(c, o);
    c
}

fn locale_get_windows_lcid(m: &mut Machine) {
    let (ident,): (Id,) = m.args();
    let s = if ident == 0 {
        String::new()
    } else {
        crate::foundation::string::try_to_rust(m, ident).unwrap_or_default()
    };
    let norm = s.replace('-', "_").to_ascii_lowercase();
    let lcid: u32 = match norm.as_str() {
        "en_us" | "en" => 0x0409,
        "en_gb" => 0x0809,
        "en_ca" => 0x1009,
        "en_au" => 0x0c09,
        "fr_fr" | "fr" => 0x040c,
        "fr_ca" => 0x0c0c,
        "fr_be" => 0x080c,
        "fr_ch" => 0x100c,
        "ar_sa" | "ar" => 0x0401,
        "ar_dz" => 0x1401,
        "ar_eg" => 0x0c01,
        "ar_ma" => 0x1801,
        "ar_tn" => 0x1c01,
        "de_de" | "de" => 0x0407,
        "es_es" | "es" => 0x0c0a,
        "es_mx" => 0x080a,
        "it_it" | "it" => 0x0410,
        "pt_br" => 0x0416,
        "pt_pt" | "pt" => 0x0816,
        "nl_nl" | "nl" => 0x0413,
        "ru_ru" | "ru" => 0x0419,
        "ja_jp" | "ja" => 0x0411,
        "ko_kr" | "ko" => 0x0412,
        "zh_cn" | "zh_hans" | "zh_hans_cn" => 0x0804,
        "zh_tw" | "zh_hant" | "zh_hant_tw" => 0x0404,
        "tr_tr" | "tr" => 0x041f,
        "pl_pl" | "pl" => 0x0415,
        _ => match norm.split('_').next().unwrap_or("") {
            "fr" => 0x040c,
            "ar" => 0x0401,
            "de" => 0x0407,
            "es" => 0x0c0a,
            "it" => 0x0410,
            "pt" => 0x0816,
            "nl" => 0x0413,
            "ru" => 0x0419,
            "ja" => 0x0411,
            "ko" => 0x0412,
            "zh" => 0x0804,
            "tr" => 0x041f,
            "pl" => 0x0415,
            _ => 0x0409,
        },
    };
    m.ret_u32(lcid);
}

fn locale_create(m: &mut Machine) {
    let (_alloc, identifier): (GuestPtr, Id) = m.args();
    let cls = objc::class_named(m, "NSLocale");
    let l = msg(m, cls, "alloc", &[]);
    let r = msg(m, l, "initWithLocaleIdentifier:", &[identifier]);
    m.ret_u32(r);
}

pub const FUNCTIONS: &[(&str, HostFn)] = &[
    ("_CFLocaleGetSystem", locale_get_system),
    ("_CFLocaleCopyCurrent", locale_copy_current),
    ("_CFLocaleCreateCopy", locale_create_copy),
    ("_CFLocaleGetValue", locale_get_value),
    ("_CFLocaleGetIdentifier", locale_get_identifier),
    ("_CFLocaleCopyPreferredLanguages", locale_copy_preferred_languages),
    ("_CFLocaleCopyAvailableLocaleIdentifiers", locale_copy_available_identifiers),
    ("_CFLocaleCreate", locale_create),
    ("_CFLocaleGetWindowsLocaleCodeFromLocaleIdentifier", locale_get_windows_lcid),
];

pub const DATA: &[(&str, DataFn)] = &[
    ("_kCFLocaleCountryCode", locale_country_code),
    ("_kCFLocaleLanguageCode", locale_language_code),
    ("_kCFLocaleCurrencyCode", locale_currency_code),
    ("_kCFLocaleIdentifier", locale_identifier),
];
