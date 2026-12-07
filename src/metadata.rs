pub fn get_textdir(dirname: &str) -> Option<&Metadata> {
    for (dir, meta) in METADATA {
        if dirname == *dir {
            return Some(meta);
        }
    }
    None
}

#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct Text {
    pub title: &'static str,
    pub commentary: &'static str,
}

#[derive(Debug, serde::Serialize)]
pub struct Metadata {
    pub title: &'static str,
    pub texts: &'static [(&'static str, Text)],
}

impl Metadata {
    pub fn get_text(&self, textfile: &str) -> Option<&Text> {
        for (file, text) in self.texts {
            if textfile == *file {
                return Some(text);
            }
        }
        None
    }
}

pub static METADATA: &[(&str, Metadata)] = &[
    (
        "aldre_lagar",
        Metadata {
            title: "Äldre lagar",
            texts: &[
                (
                    "SkL.html",
                    Text {
                        title: "Skånelagen, enligt Holm B 76",
                        commentary: "txt 1203-12 / ms 1300-25",
                    },
                ),
                (
                    "AVgL.html",
                    Text {
                        title: "Äldre Västgötalagen, enligt Holm B 59",
                        commentary: "txt ca 1220 / ms ca 1280",
                    },
                ),
                (
                    "GL.html",
                    Text {
                        title: "Gutalagen, enligt Holm B 64",
                        commentary: "ms ca 1350",
                    },
                ),
                (
                    "OgL.html",
                    Text {
                        title: "Östgötalagen, enligt Holm B 50",
                        commentary: "txt 1280–90 / ms ca 1350",
                    },
                ),
                (
                    "YVgL.html",
                    Text {
                        title: "Yngre Västgötalagen, enligt Holm B 58",
                        commentary: "txt ca 1280 / ms ca 1350",
                    },
                ),
                (
                    "DL.html",
                    Text {
                        title: "Äldre Västmannalagen / Dalalagen, enligt Holm B 54",
                        commentary: "txt ca 1280",
                    },
                ),
                (
                    "UL.html",
                    Text {
                        title: "Upplandslagen, enligt Ups B 12",
                        commentary: "ms ca 1350",
                    },
                ),
                (
                    "HL.html",
                    Text {
                        title: "Hälsingelagen, enligt Ups B 49",
                        commentary: "ms 1350–1400",
                    },
                ),
                (
                    "VmL.html",
                    Text {
                        title: "Yngre Västmannalagen enligt Holm B 57",
                        commentary: "txt 1300–25 / ms 1300-50",
                    },
                ),
                (
                    "BjR.html",
                    Text {
                        title: "Bjärköarätten, enligt Holm B 58",
                        commentary: "ms ca 1350",
                    },
                ),
                (
                    "SmL_Kb.html",
                    Text {
                        title: "Smålandslagens Kyrkobalk",
                        commentary: "ms 1350–1400",
                    },
                ),
                (
                    "SdmL.html",
                    Text {
                        title: "Södermannalagen, enligt Holm B 53",
                        commentary: "txt 1327 / ms ca 1330",
                    },
                ),
                (
                    "SdmL-A.html",
                    Text {
                        title: "Södermannalagen, enligt Holm B 53 [Utdrag?]",
                        commentary: "txt 1327 / ms ca 1330",
                    },
                ),
                (
                    "MEL.html",
                    Text {
                        title: "Magnus Erikssons Landslag, enligt AM 51",
                        commentary: "txt ca 1350 / ms ca 1350",
                    },
                ),
                (
                    "MESt.html",
                    Text {
                        title: "Magnus Erikssons Stadslag, enligt Holm B 154",
                        commentary: "txt 1357 / ms 1400–50",
                    },
                ),
            ],
        },
    ),
    (
        "aldre_profan",
        Metadata {
            title: "Äldre övrigt profan prosa",
            texts: &[(
                "Ks.html",
                Text {
                    title: "Kungastyrelsen, efter Bureus utgåva (förkommen handskrift)",
                    commentary: "Bureus 1632",
                },
            )],
        },
    ),
    (
        "aldre_religios",
        Metadata {
            title: "Äldre religiös prosa",
            texts: &[
                (
                    "Legendarium-B.html",
                    Text {
                        title: "Fornsvenska legendariet, enligt Ups C 528",
                        commentary: "txt 1276–1308 / ms 1400-50",
                    },
                ),
                (
                    "Moses-B.html",
                    Text {
                        title: "Pentateuchparafrasen, enligt Holm A1",
                        commentary: "txt 1300–50 / ms 1526",
                    },
                ),
                (
                    "Birgitta_aut-B.html",
                    Text {
                        title: "Birgittas uppenbarelser, fsv original",
                        commentary: "1340–1370",
                    },
                ),
            ],
        },
    ),
];
