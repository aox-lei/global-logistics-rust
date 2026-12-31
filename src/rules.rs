// Adapted from erikwang2013/global-logistics v2.0.5, src/Resources/detector-rules.php.
// Copyright (c) 2026 erikwang2013. MIT License. See LICENSE and NOTICE.md.

use crate::{Carrier, Channel};
use Channel::{Domestic, International};
use Kind::{Format, Prefix};

#[derive(PartialEq, Eq)]
pub(crate) enum Kind {
    Prefix,
    Format,
}

pub(crate) struct Rule {
    pub pattern: &'static str,
    pub carrier: Carrier,
    pub kind: Kind,
}

const fn rule(
    pattern: &'static str,
    channel: Channel,
    code: &'static str,
    name: &'static str,
    kind: Kind,
) -> Rule {
    Rule {
        pattern,
        carrier: Carrier {
            code,
            name,
            channel,
        },
        kind,
    }
}

// 顺序与上游数组一致。仅明确列出的固定前缀允许自动填写，纯数字和邮政格式只提供建议。
#[rustfmt::skip]
pub(crate) static RULES: &[Rule] = &[
    rule(r"^SF[0-9]{10,12}$", Domestic, "sf", "顺丰速运", Prefix),
    rule(r"^SF[0-9]{13}$", International, "sf-international", "顺丰国际", Prefix),
    rule(r"^JT[0-9]{10,15}$", Domestic, "jt", "极兔速递", Prefix),
    rule(r"^YD[0-9]{8,16}$", Domestic, "yd", "韵达快递", Prefix),
    rule(r"^77[0-9]{11}$", Domestic, "sto", "申通快递", Format),
    rule(r"^3[0-9]{12}$", Domestic, "zjs", "宅急送", Format),
    rule(r"^32[0-9]{10}$", Domestic, "zto-freight", "中通快运", Format),
    rule(r"^6[0-9]{11}$", Domestic, "dainiao", "丹鸟物流", Format),
    rule(r"^3[0-9]{11}$", International, "purolator", "Purolator", Format),
    rule(r"^[0-9]{13}$", Domestic, "zto", "中通快递", Format),
    rule(r"^[0-9]{12}$", Domestic, "uc", "优速快递", Format),
    rule(r"^[0-9]{14}$", Domestic, "tiantian", "天天快递", Format),
    rule(r"^[0-9]{9}$", International, "tnt", "TNT", Format),
    rule(r"^[0-9]{20}$", Domestic, "suning", "苏宁物流", Format),
    rule(r"^YT[0-9]{10,12}$", Domestic, "yto", "圆通速递", Prefix),
    rule(r"^YT[0-9]{13,14}$", International, "yunexpress", "云途物流", Prefix),
    rule(r"^JD0[0-9]{15}$", International, "yodel", "Yodel", Prefix),
    rule(r"^JD[A-Z0-9]{8,18}$", Domestic, "jd", "京东物流", Prefix),
    rule(r"^CA[0-9]{9,12}$", Domestic, "cainiao", "菜鸟", Prefix),
    rule(r"^YMD[0-9]{9,14}$", Domestic, "ymd", "壹米滴答", Prefix),
    rule(r"^SJ[0-9]{10}$", Domestic, "sxjd", "顺心捷达", Prefix),
    rule(r"^[KB][0-9]{11}$", Domestic, "cre", "中铁快运", Format),
    rule(r"^E[A-Z][0-9]{9}CN$", Domestic, "ems", "EMS", Format),
    rule(r"^R[A-Z][0-9]{9}CN$", Domestic, "china-post", "中国邮政", Format),
    rule(r"^HT[0-9]{10,14}$", Domestic, "ht", "百世快递", Prefix),
    rule(r"^DPK[0-9]{8,12}$", Domestic, "debon", "德邦快递", Prefix),
    rule(r"^DB[0-9]{8,14}$", Domestic, "debon", "德邦快递", Prefix),
    rule(r"^KY[0-9]{8,14}$", Domestic, "ky", "跨越速运", Prefix),
    rule(r"^ANE[0-9]{8,14}$", Domestic, "ane", "安能物流", Prefix),
    rule(r"^DHL[0-9]{10,15}$", International, "dhl", "DHL", Prefix),
    rule(r"^1Z[0-9A-Z]{16}$", International, "ups", "UPS", Prefix),
    rule(r"^LP[0-9]{14,20}$", International, "cainiao-intl", "菜鸟国际", Prefix),
    rule(r"^4PX[0-9]{10,15}$", International, "fourpx", "递四方", Prefix),
    rule(r"^TV[0-9]{14}$", International, "evri", "Evri", Prefix),
    rule(r"^KK[0-9]{10,12}[A-Z]{2}$", International, "kerry", "Kerry Express", Prefix),
    rule(r"^[CD]1[0-9]{13}$", International, "ontrac", "OnTrac", Format),

    // 各国邮政及燕文的 S10 格式，保留后面的通用 FedEx 候选。
    rule(r"^[A-Z]{2}[0-9]{9}GB$", International, "royal-mail", "Royal Mail", Format),
    rule(r"^[A-Z]{2}[0-9]{9}JP$", International, "japan-post", "日本邮政", Format),
    rule(r"^[A-Z]{2}[0-9]{9}BR$", International, "correios", "巴西邮政", Format),
    rule(r"^[A-Z]{2}[0-9]{9}HK$", International, "hong-kong-post", "香港邮政", Format),
    rule(r"^[A-Z]{2}[0-9]{9}KR$", International, "korea-post", "韩国邮政", Format),
    rule(r"^[A-Z]{2}[0-9]{9}FR$", International, "la-poste", "法国邮政", Format),
    rule(r"^[A-Z]{2}[0-9]{9}NZ$", International, "nz-post", "新西兰邮政", Format),
    rule(r"^[A-Z]{2}[0-9]{9}IT$", International, "poste-italiane", "意大利邮政", Format),
    rule(r"^[A-Z]{2}[0-9]{9}RU$", International, "russia-post", "俄罗斯邮政", Format),
    rule(r"^[A-Z]{2}[0-9]{9}SG$", International, "singapore-post", "新加坡邮政", Format),
    rule(r"^[A-Z]{2}[0-9]{9}CH$", International, "swiss-post", "瑞士邮政", Format),
    rule(r"^[A-Z]{2}[0-9]{9}BE$", International, "bpost", "比利时邮政", Format),
    rule(r"^[A-Z]{2}[0-9]{9}ES$", International, "correos", "西班牙邮政", Format),
    rule(r"^[A-Z]{2}[0-9]{9}AT$", International, "austrian-post", "奥地利邮政", Format),
    rule(r"^[A-Z]{2}[0-9]{9}NO$", International, "bring", "Bring", Format),
    rule(r"^[A-Z]{2}[0-9]{9}TH$", International, "thailand-post", "泰国邮政", Format),
    rule(r"^[A-Z]{2}[0-9]{9}TW$", International, "chunghwa-post", "中华邮政", Format),
    rule(r"^[A-Z]{2}[0-9]{9}EE$", International, "omniva", "Omniva", Format),
    rule(r"^[A-Z]{2}[0-9]{9}FI$", International, "posti", "Posti", Format),
    rule(r"^[A-Z]{2}[0-9]{9}(SE|DK)$", International, "postnord", "PostNord", Format),
    rule(r"^[A-Z]{2}[0-9]{9}PT$", International, "ctt", "CTT", Format),
    rule(r"^[A-Z]{2}[0-9]{9}IE$", International, "an-post", "An Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}PL$", International, "poczta-polska", "Poczta Polska", Format),
    rule(r"^[A-Z]{2}[0-9]{9}IN$", International, "india-post", "India Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}MY$", International, "pos-malaysia", "Pos Malaysia", Format),
    rule(r"^[A-Z]{2}[0-9]{9}AE$", International, "emirates-post", "Emirates Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}HU$", International, "magyar-posta", "Magyar Posta", Format),
    rule(r"^[A-Z]{2}[0-9]{9}CZ$", International, "ceska-posta", "Česká pošta", Format),
    rule(r"^[A-Z]{2}[0-9]{9}GR$", International, "elta", "ELTA", Format),
    rule(r"^[A-Z]{2}[0-9]{9}VN$", International, "viettel-post", "Viettel Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}UA$", International, "ukrposhta", "Ukrposhta", Format),
    rule(r"^[A-Z]{2}[0-9]{9}TR$", International, "turkey-post", "PTT", Format),
    rule(r"^[A-Z]{2}[0-9]{9}IL$", International, "israel-post", "Israel Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}EG$", International, "egypt-post", "Egypt Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}SA$", International, "saudi-post", "Saudi Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}ZA$", International, "south-african-post", "South African Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}MX$", International, "correos-mexico", "Correos de México", Format),
    rule(r"^[A-Z]{2}[0-9]{9}AR$", International, "correo-argentino", "Correo Argentino", Format),
    rule(r"^[A-Z]{2}[0-9]{9}CL$", International, "correos-chile", "Correos de Chile", Format),
    rule(r"^[A-Z]{2}[0-9]{9}ID$", International, "pos-indonesia", "Pos Indonesia", Format),
    rule(r"^[A-Z]{2}[0-9]{9}PH$", International, "phl-post", "PHLPost", Format),
    rule(r"^[A-Z]{2}[0-9]{9}PK$", International, "pakistan-post", "Pakistan Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}KZ$", International, "kazpost", "Kazpost", Format),
    rule(r"^[A-Z]{2}[0-9]{9}RO$", International, "romania-post", "Poșta Română", Format),
    rule(r"^[A-Z]{2}[0-9]{9}HR$", International, "croatia-post", "Hrvatska pošta", Format),
    rule(r"^[A-Z]{2}[0-9]{9}SK$", International, "slovak-post", "Slovak Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}SI$", International, "slovenia-post", "Pošta Slovenije", Format),
    rule(r"^[A-Z]{2}[0-9]{9}RS$", International, "serbia-post", "Pošta Srbije", Format),
    rule(r"^[A-Z]{2}[0-9]{9}BG$", International, "bulgaria-post", "Bulgarian Posts", Format),
    rule(r"^[A-Z]{2}[0-9]{9}LT$", International, "lithuania-post", "Lietuvos paštas", Format),
    rule(r"^[A-Z]{2}[0-9]{9}LV$", International, "latvia-post", "Latvijas Pasts", Format),
    rule(r"^[A-Z]{2}[0-9]{9}MD$", International, "moldova-post", "Poșta Moldovei", Format),
    rule(r"^[A-Z]{2}[0-9]{9}AL$", International, "albania-post", "Posta Shqiptare", Format),
    rule(r"^[A-Z]{2}[0-9]{9}MT$", International, "malta-post", "MaltaPost", Format),
    rule(r"^[A-Z]{2}[0-9]{9}LU$", International, "luxembourg-post", "POST Luxembourg", Format),
    rule(r"^[A-Z]{2}[0-9]{9}IS$", International, "iceland-post", "Íslandspóstur", Format),
    rule(r"^[A-Z]{2}[0-9]{9}CY$", International, "cyprus-post", "Cyprus Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}BY$", International, "belarus-post", "Belpochta", Format),
    rule(r"^[A-Z]{2}[0-9]{9}MK$", International, "macedonia-post", "Makedonska Pošta", Format),
    rule(r"^[A-Z]{2}[0-9]{9}BA$", International, "bosnia-post", "BH Pošta", Format),
    rule(r"^[A-Z]{2}[0-9]{9}DE$", International, "deutsche-post", "Deutsche Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}ME$", International, "montenegro-post", "Montenegro Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}AD$", International, "andorra-post", "Andorra Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}MC$", International, "monaco-post", "La Poste Monaco", Format),
    rule(r"^[A-Z]{2}[0-9]{9}LI$", International, "liechtenstein-post", "Liechtenstein Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}SM$", International, "san-marino-post", "Poste San Marino", Format),
    rule(r"^[A-Z]{2}[0-9]{9}VA$", International, "vatican-post", "Poste Vaticane", Format),
    rule(r"^[A-Z]{2}[0-9]{9}GI$", International, "gibraltar-post", "Royal Gibraltar Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}JE$", International, "jersey-post", "Jersey Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}GG$", International, "guernsey-post", "Guernsey Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}IM$", International, "isle-of-man-post", "Isle of Man Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}FO$", International, "faroe-post", "Posta Faroe Islands", Format),
    rule(r"^[A-Z]{2}[0-9]{9}GL$", International, "greenland-post", "Post Greenland", Format),
    rule(r"^[A-Z]{2}[0-9]{9}AX$", International, "aland-post", "Post Åland", Format),
    rule(r"^[A-Z]{2}[0-9]{9}NL$", International, "postnl", "PostNL", Format),
    rule(r"^[A-Z]{2}[0-9]{9}CO$", International, "colombia-post", "哥伦比亚 4-72", Format),
    rule(r"^[A-Z]{2}[0-9]{9}PE$", International, "peru-post", "Serpost", Format),
    rule(r"^[A-Z]{2}[0-9]{9}UY$", International, "uruguay-post", "Correo Uruguayo", Format),
    rule(r"^[A-Z]{2}[0-9]{9}PY$", International, "paraguay-post", "Correo Paraguayo", Format),
    rule(r"^[A-Z]{2}[0-9]{9}BO$", International, "bolivia-post", "Correos de Bolivia", Format),
    rule(r"^[A-Z]{2}[0-9]{9}EC$", International, "ecuador-post", "Correos del Ecuador", Format),
    rule(r"^[A-Z]{2}[0-9]{9}VE$", International, "venezuela-post", "Ipostel", Format),
    rule(r"^[A-Z]{2}[0-9]{9}CR$", International, "costa-rica-post", "Correos de Costa Rica", Format),
    rule(r"^[A-Z]{2}[0-9]{9}PA$", International, "panama-post", "Correos de Panamá", Format),
    rule(r"^[A-Z]{2}[0-9]{9}DO$", International, "dominican-post", "INPOSDOM", Format),
    rule(r"^[A-Z]{2}[0-9]{9}GT$", International, "guatemala-post", "Correo de Guatemala", Format),
    rule(r"^[A-Z]{2}[0-9]{9}HN$", International, "honduras-post", "HonduCorreo", Format),
    rule(r"^[A-Z]{2}[0-9]{9}SV$", International, "el-salvador-post", "Correos de El Salvador", Format),
    rule(r"^[A-Z]{2}[0-9]{9}NI$", International, "nicaragua-post", "Correos de Nicaragua", Format),
    rule(r"^[A-Z]{2}[0-9]{9}CU$", International, "cuba-post", "Correos de Cuba", Format),
    rule(r"^[A-Z]{2}[0-9]{9}JM$", International, "jamaica-post", "Jamaica Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}TT$", International, "trinidad-post", "TTPOST", Format),
    rule(r"^[A-Z]{2}[0-9]{9}BB$", International, "barbados-post", "Barbados Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}BS$", International, "bahamas-post", "Bahamas Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}SR$", International, "suriname-post", "Suriname Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}GY$", International, "guyana-post", "Guyana Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}MA$", International, "morocco-post", "Barid Al-Maghrib", Format),
    rule(r"^[A-Z]{2}[0-9]{9}DZ$", International, "algeria-post", "Algérie Poste", Format),
    rule(r"^[A-Z]{2}[0-9]{9}TN$", International, "tunisia-post", "La Poste Tunisienne", Format),
    rule(r"^[A-Z]{2}[0-9]{9}KE$", International, "kenya-post", "Posta Kenya", Format),
    rule(r"^[A-Z]{2}[0-9]{9}NG$", International, "nigeria-post", "NIPOST", Format),
    rule(r"^[A-Z]{2}[0-9]{9}ET$", International, "ethiopia-post", "Ethiopia Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}GH$", International, "ghana-post", "Ghana Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}TZ$", International, "tanzania-post", "Tanzania Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}UG$", International, "uganda-post", "Uganda Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}RW$", International, "rwanda-post", "Rwanda Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}ZM$", International, "zambia-post", "Zampost", Format),
    rule(r"^[A-Z]{2}[0-9]{9}ZW$", International, "zimbabwe-post", "Zimpost", Format),
    rule(r"^[A-Z]{2}[0-9]{9}MZ$", International, "mozambique-post", "Mozambique Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}AO$", International, "angola-post", "Correios de Angola", Format),
    rule(r"^[A-Z]{2}[0-9]{9}SN$", International, "senegal-post", "La Poste Sénégalaise", Format),
    rule(r"^[A-Z]{2}[0-9]{9}CI$", International, "ivory-coast-post", "La Poste de Côte d'Ivoire", Format),
    rule(r"^[A-Z]{2}[0-9]{9}CM$", International, "cameroon-post", "Cameroon Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}MU$", International, "mauritius-post", "Mauritius Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}QA$", International, "qatar-post", "Qatar Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}KW$", International, "kuwait-post", "Kuwait Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}BH$", International, "bahrain-post", "Bahrain Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}BD$", International, "bangladesh-post", "Bangladesh Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}NP$", International, "nepal-post", "Nepal Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}LK$", International, "sri-lanka-post", "Sri Lanka Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}MM$", International, "myanmar-post", "Myanmar Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}KH$", International, "cambodia-post", "Cambodia Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}LA$", International, "laos-post", "Laos Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}MN$", International, "mongolia-post", "Mongolia Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}GE$", International, "georgia-post", "Georgian Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}AZ$", International, "azerbaijan-post", "Azərpoçt", Format),
    rule(r"^[A-Z]{2}[0-9]{9}AM$", International, "armenia-post", "HayPost", Format),
    rule(r"^[A-Z]{2}[0-9]{9}UZ$", International, "uzbekistan-post", "Uzbekistan Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}KG$", International, "kyrgyzstan-post", "Kyrgyz Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}TJ$", International, "tajikistan-post", "Tajikistan Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}TM$", International, "turkmenistan-post", "Turkmenistan Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}AF$", International, "afghanistan-post", "Afghanistan Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}BT$", International, "bhutan-post", "Bhutan Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}MV$", International, "maldives-post", "Maldives Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}BN$", International, "brunei-post", "Brunei Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}PG$", International, "papua-post", "Papua New Guinea Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}FJ$", International, "fiji-post", "Fiji Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}WS$", International, "samoa-post", "Samoa Post", Format),
    rule(r"^[A-Z]{2}[0-9]{9}(YP|YW|YE|YL)$", International, "yanwen", "燕文物流", Format),
    rule(r"^[A-Z]{2}[0-9]{9}[A-Z]{2}$", International, "fedex", "FedEx", Format),

    // 其余前缀和数字格式。
    rule(r"^AUP[0-9]{8,12}$", International, "australia-post", "Australia Post", Prefix),
    rule(r"^JJFI[0-9]{16}$", International, "posti", "Posti", Prefix),
    rule(r"^3S[A-Z0-9]{11,13}$", International, "postnl", "PostNL", Prefix),
    rule(r"^[0-9]{15}$", International, "delhivery", "Delhivery", Format),
    rule(r"^[0-9]{16}$", International, "canada-post", "Canada Post", Format),
    rule(r"^[0-9]{24}$", International, "inpost", "InPost", Format),
    rule(r"^FEDEX[0-9]{10,15}$", International, "fedex", "FedEx", Prefix),
    rule(r"^GM[0-9]{9}$", International, "dhl", "DHL", Prefix),
    rule(r"^LH[0-9]{10,12}$", International, "dhl", "DHL", Prefix),
    rule(r"^94[0-9]{16,22}$", International, "usps", "USPS", Format),
    // 等价于 ^(?!77)\d{10}$。首位非 7，或首位为 7 且次位非 7。
    rule(r"^(?:[0-689][0-9]|7[0-689])[0-9]{8}$", International, "dhl", "DHL", Format),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn rule_inventory_and_carrier_names() {
        assert_eq!(RULES.len(), 187);
        assert_eq!(
            RULES
                .iter()
                .filter(|r| r.carrier.channel == Domestic)
                .count(),
            24
        );
        let mut carriers = HashMap::new();
        for rule in RULES {
            let c = rule.carrier;
            assert!(!c.code.is_empty() && !c.name.trim().is_empty());
            if let Some(previous) = carriers.insert(c.code, c) {
                assert_eq!(previous, c);
            }
        }
        assert_eq!(carriers.len(), 180);
    }
}
