//! Words of texts that are not English, for the lexical side of retrieval.
//! Fixed rules and small word lists: no model, no dictionary, no download.
//!
//! - Chinese, Japanese and Korean do not separate words (or, in Korean, glue
//!   particles to them): what is left between common function words is cut
//!   into pairs of characters, which match exactly or not at all.
//! - German, Spanish, French, Italian, Portuguese and Russian: their own
//!   function words are dropped, their own Snowball stemmer runs, and
//!   accents are folded, so "configuración" and "configuracion" agree.
//!
//! An English text gets `None` here and is read as it always was. The
//! language is told by the script, or by function words that English does not
//! have; a short text without any stays English.

use rust_stemmers::{Algorithm, Stemmer};
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

/// Goes up whenever a text would be read differently: an index snapshot
/// taken by another version is built again (see `Engine::snapshot_tag`).
pub const VERSION: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lang {
    Zh,
    Ja,
    Ko,
    De,
    Es,
    Fr,
    It,
    Pt,
    Ru,
}

/// Function words, as they come out of splitting at everything that is no
/// letter or digit ("l'équipe" gives "l"). The first list of each pair tells
/// the language; the second holds those that are English words too, or say
/// little about which language it is: dropped, but no evidence.
#[rustfmt::skip]
const LATIN: &[(Lang, &str, &str)] = &[
    (Lang::De,
     "der das und ist nicht ein eine einen einem einer eines ich wir ihr sie mit für von vom zu zum zur auf im dem den des bei beim \
      sind wird werden wurde wurden haben hat habe hatte unser unsere unserer unserem unseren mein meine meiner meinem meinen dein \
      deine welche welcher welches welchen welchem wie wo wann warum wer wen wem wieviel wieso womit wofür wohin woher worauf aus \
      nach über unter vor durch gegen ohne um als auch nur noch schon sich kann können muss müssen soll sollen darf dürfen möchte \
      bitte mir mich dir dich uns euch dieser diese dieses diesem diesen kein keine keinen keiner wenn weil dass damit aber oder \
      sowie zwischen immer jeder jede jedes jeden alle allen es er seit bis dort hier gibt nutzt nutzen benutzt verwendet verwenden \
      macht machen heißt eigentlich gerade dann denn doch mal sein seine seiner ihre ihren ihrer etwas lautet",
     "die in an am was war so also hat man was ab da"),
    (Lang::Es,
     "el los las una unos unas del al y en que qué es son está están fue ser estar con para por cuál cuáles cómo dónde cuándo quién \
      quiénes cuánto cuánta cuántos cuántas porque pero su sus nuestro nuestra nuestros nuestras mi mis tu tus se lo le les nos yo \
      hay tiene tienen tenemos tengo hace hacer debe deben debemos puede pueden puedo podemos como más muy sin sobre entre desde \
      hasta cuando donde también ya si este esta estos estas ese esa esos esas eso esto aquel usa usan usamos uso cada todo toda \
      todos todas otro otra algo alguien soy somos estoy estamos ha han hemos había quiero necesito llama antes después según",
     "la de a un me no solo o e he van"),
    (Lang::Fr,
     "le les une des du et est sont être avec pour par dans sur sous que qui quoi quel quelle quels quelles où quand comment \
      pourquoi combien lequel laquelle notre nos votre vos mon ma mes ton ta tes sa ses leur leurs ce cet cette ces ça il elle ils \
      elles nous vous je j l d qu c n m s t se ne pas plus ou mais donc car si au aux en y sans entre depuis jusqu avant après \
      chez vers très aussi tout toute tous toutes peut peuvent peux doit doivent dois faut fait faire avons avez ont ai avait était \
      été suis sommes quelqu chaque même lors dont utilise utilisons utilisent sert est-ce appelle",
     "la de a on me son sont as an tu un"),
    (Lang::It,
     "il gli della dello delle degli dell del dei dal dalla dalle dallo dall nel nella nelle nello nell nei sul sulla sulle sullo \
      sull sui al alla alle allo all agli ai e è sono che chi cosa quale quali quanto quanta quanti quante come dove quando perché \
      perchè con per tra fra una uno un di da non più anche ma se nostro nostra nostri nostre mio mia miei mie suo sua suoi sue tuo \
      tua ci si lo le mi ti vi noi voi io lui lei loro questo questa questi queste quel quella quelli quelle quello c ha hanno ho \
      abbiamo hai deve devono devo dobbiamo può possono posso possiamo viene vengono fa fare essere stato stata senza dopo prima \
      ogni tutto tutti tutta tutte usa usiamo usano uso serve chiama sempre solo già ancora qualcosa mentre entro cui",
     "la a i in o l d po"),
    (Lang::Pt,
     "os um uma uns umas do da dos das no na nos nas ao aos à às pelo pela pelos pelas em e é são está estão foi ser estar com para \
      por que quê qual quais como onde quando quem quanto quanta quantos quantas porque porquê mas ou se não mais muito também já \
      nosso nossa nossos nossas meu minha meus minhas seu sua seus suas teu tua eu nós ele ela eles elas você vocês isso isto este \
      esta estes estas esse essa esses essas aquele aquela tem têm temos tenho faz fazer deve devem devemos preciso pode podem posso \
      podemos sem sobre entre desde até antes depois cada todo toda todos todas outro outra algo alguém usa usam usamos uso sou somos \
      estou estamos há num numa deste desta nesse nessa qualquer sempre fica chama lhe",
     "o a as me de só so"),
];

/// Listed words that also turn up in English, as words, commands or names:
/// dropped like the rest, but no evidence.
const ENGLISH_TOO: &str = "come per non chi comment plus car par pour tout sin son dos den dies ton mon use serve usa prima mia lo di fa \
    si ha ah mal mit von com todo todos os es em ci sa das ser une";

/// Words of asking for something, which a prompt has whatever it is about
/// ("explain", "write", "a good example"): dropped, and no evidence.
#[rustfmt::skip]
const ASKING: &[(Lang, &str)] = &[
    (Lang::De, "du dich dir dein deine ihn ihm ihnen pro ins ans beim vom zum zur ab kannst könntest gibt schreib schreibe schreiben erklär erkläre erklären zeig zeige zeigen gib gebe geben hilf hilfe helfen sag sagen wissen weiß \
        brauche brauchen empfiehl empfehlen empfehlung unterschied beispiel beste besten besser gut gute guten idee frage einfach einfache \
        kurz kurze kurzen danke hallo erstelle erstellen mach vorschlag vorschlagen paar gilt gelten schau schauen will wollen"),
    (Lang::Es, "mí ti le les lo se nos te unos unas escribe escribir escríbeme explica explicar explícame muestra muéstrame dame dime ayuda ayúdame ayudar necesita quieres \
        recomienda recomiéndame sugiere diferencia ejemplo mejor mejores bueno buena idea pregunta simple corto corta gracias hola crea crear \
        haz hazme saber sé forma manera cosa cosas vez"),
    (Lang::Fr, "à au aux en pour par moi toi lui leur leurs te se peux peut écris écrire rédige rédiger explique expliquer montre montrer donne donner dis dire aide aider besoin veux voudrais aimerais \
        recommande conseille suggère différence exemple meilleur meilleure meilleurs bon bonne bien idée question simple simplement court \
        courte merci bonjour crée créer savoir sais façon manière chose choses fois petit petite"),
    (Lang::It, "per la lo le li gli su di te mi ti ci vi puoi può scrivi scrivere scrivimi spiega spiegare spiegami mostra mostrami dammi dimmi aiuta aiutami aiutare bisogno voglio vorrei \
        consiglia consigli consigliami suggerisci differenza esempio migliore migliori buono buona bene idea domanda semplice breve grazie \
        ciao crea creare sapere so modo maniera cose volta fammi"),
    (Lang::Pt, "com e o há lo la te se lhe nos podes pode escreve escreva escrever explica explique explicar mostra mostre mostrar dá dê diz diga ajuda ajude ajudar quero queria \
        recomenda recomende sugere sugira diferença exemplo melhor melhores bom boa bem ideia pergunta simples curto curta obrigado obrigada \
        olá cria crie criar saber sei forma maneira jeito coisa coisas vez"),
    (Lang::Ru, "всё все кто этого него её напиши написать объясни объяснить покажи показать дай дать скажи сказать помоги помочь помощь хочу хотел посоветуй \
        порекомендуй предложи разница разницу пример лучший лучшие хороший хорошо идея вопрос простой просто короткий коротко спасибо \
        привет создай создать знать знаю способ сделай сделать нужен нужна"),
];

/// Function words of Russian; its script tells the language.
const RUSSIAN: &str = "и в во не что он на я с со как а то все она так его но да ты к у же вы за бы по только ее её мне было вот от меня \
    еще ещё нет о из ему теперь когда даже ну ли если уже или ни быть был него до вас нибудь опять уж вам ведь там потом себя ничего ей \
    может они тут где есть надо ней для мы тебя их чем была сам чтоб чтобы без будто чего раз тоже себе под будет ж тогда кто этот того \
    потому этого какой какая какое какие каком каких какую какого каким совсем ним здесь этом один почти мой моя мои мое моё моего моей \
    тем нее неё сейчас были куда зачем всех никогда можно при наконец два об другой хоть после над больше тот через эти нас про всего \
    них много разве три эту эта это этой перед иногда лучше чуть том нельзя такой им более всегда конечно всю между наш наша наше наши \
    нашего нашей нашем наших нашу нашим нужно сколько почему свой своя свои свое своё свою своих своей у меня пожалуйста используется \
    используем использует используют который которая которые которое которую которой которого является который нам";

/// Common function words of Chinese: a text is cut at them, longest first,
/// so that no pair of characters runs across one.
#[rustfmt::skip]
const CHINESE: &[&str] = &[
    "帮我写", "写一个", "写一段", "写一封", "写个", "解释", "说明", "告诉", "介绍", "推荐", "建议", "区别", "举个例子", "例子", "最好", "比较", "问题",
    "方法", "办法", "谢谢", "你好", "一些", "一种", "一段", "一份", "有什么", "简单", "看看", "知道", "希望", "想要",
    "为什么", "是什么", "什么时候", "怎么样", "是不是", "有没有", "多长时间", "哪一个", "什么", "怎么", "怎样", "如何", "哪个", "哪些", "哪里",
    "哪儿", "哪天", "哪种", "多少", "多久", "几个", "几点", "时候", "我们", "你们", "他们", "她们", "它们", "咱们", "这个", "那个", "这些",
    "那些", "这里", "那里", "一个", "一下", "可以", "应该", "需要", "必须", "如果", "因为", "所以", "但是", "而且", "或者", "以及", "并且",
    "然后", "就是", "还是", "已经", "正在", "目前", "现在", "请问", "帮我", "请", "的", "了", "在", "是", "我", "你", "他", "她", "它", "和",
    "与", "或", "也", "都", "就", "才", "又", "再", "还", "吗", "呢", "吧", "啊", "呀", "把", "被", "让", "给", "对", "从", "到", "向", "由",
    "于", "以", "之", "而", "且", "这", "那", "哪", "谁", "几", "很", "太", "着", "过", "地", "得", "个", "会", "能", "要", "有", "没", "不",
    "用", "为", "所", "跟", "等", "及", "并", "做", "想", "说", "来", "去", "里", "上", "下", "中",
];

/// Common Japanese words written in kanji: asking, and the stems of everyday
/// verbs, which stand alone once the kana around them are gone.
#[rustfmt::skip]
const JAPANESE: &[&str] = &[
    "使", "使用", "思", "言", "見", "行", "来", "出", "入", "書", "読", "教", "知", "作", "何", "何時", "時", "事", "物", "者", "方", "人", "今",
    "私", "僕", "俺", "自分", "誰", "前", "後", "中", "上", "下", "間", "的", "等", "方法", "必要", "場合", "説明", "違", "例", "簡単", "最近",
    "一番", "欲", "合", "取", "付", "持", "始", "続", "変", "良", "多", "少", "短", "長", "新", "他", "分", "回", "度", "別", "全部", "全", "毎", "際", "点",
];

/// What Korean glues to a word: longest first.
#[rustfmt::skip]
const KOREAN_ENDS: &[&str] = &[
    "하는데요", "하려는데", "하려면", "하는지", "하는데", "되는데", "되는지", "했는데", "있는데", "없는데", "하려고", "는데요", "줄래요", "을까요", "습니까", "할까요",
    "하거나", "하지만", "하면서", "하니까", "는데", "는지", "려면", "려고", "하게", "하면", "하지", "했던", "면서", "지만", "네요", "어요", "아요", "세요", "을까", "할까", "줄래", "줘요",
    "에서는", "으로는", "에게서", "이라는", "입니다", "합니다", "됩니다", "습니다", "하나요", "되나요", "인가요", "있나요", "했나요", "이에요",
    "에서", "에게", "으로", "까지", "부터", "보다", "처럼", "마다", "이나", "이랑", "하고", "하는", "하기", "해야", "해서", "한다", "된다",
    "되는", "이다", "예요", "라는", "라고", "에는", "에도", "과의", "와의", "은", "는", "이", "가", "을", "를", "의", "에", "로", "와", "과",
    "도", "만", "랑", "나",
];

/// Korean words that say nothing of the subject.
#[rustfmt::skip]
const KOREAN: &[&str] = &[
    "우리", "저희", "저는", "제가", "나는", "내가", "무엇", "무엇을", "뭐", "뭘", "뭐가", "뭐야", "어디", "어디에", "어디서", "언제", "누가",
    "누구", "왜", "어떻게", "어떤", "어느", "무슨", "몇", "얼마나", "그", "이", "저", "것", "수", "때", "및", "또는", "그리고", "하지만",
    "있는", "있다", "있어", "없는", "없다", "하는", "한다", "해줘", "해", "주세요", "해주세요", "합니다", "대한", "대해", "위한", "위해",
    "알려줘", "알려", "설명해줘", "설명", "써줘", "작성해줘", "도와줘", "추천해줘", "추천", "차이", "차이점", "예시", "방법", "가장", "좋은",
    "좋을까", "해야", "하고", "싶어", "싶은데", "만들어줘", "만들어", "보여줘", "필요해", "필요한", "간단한", "간단하게", "짧은", "줘", "있을까",
    "하면", "할", "한", "하나", "하려면", "싶은", "않는", "않은", "않고", "있을", "하지", "말고", "대신", "같은", "이런", "그런",
    "좀", "다시", "모든", "항상", "지금", "현재", "사용하는", "사용한다", "사용", "쓰는", "써", "되는", "된다", "내", "제", "더", "꼭",
];

/// Snowball knows no word of these scripts; each is a run of its own.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Script {
    Han,
    Hiragana,
    Katakana,
    Hangul,
    /// Written with spaces: Latin, Cyrillic, digits.
    Spaced,
    /// No letter or digit.
    Gap,
}

fn script(c: char) -> Script {
    match c {
        '\u{3400}'..='\u{4dbf}'
        | '\u{4e00}'..='\u{9fff}'
        | '\u{f900}'..='\u{faff}'
        | '\u{20000}'..='\u{323af}'
        | '々' => Script::Han,
        '\u{3041}'..='\u{309f}' => Script::Hiragana,
        // The long-vowel mark, but not the middle dot between two names.
        '\u{30a1}'..='\u{30fa}'
        | '\u{30fc}'..='\u{30ff}'
        | '\u{31f0}'..='\u{31ff}'
        | '\u{ff66}'..='\u{ff9f}' => Script::Katakana,
        '\u{ac00}'..='\u{d7af}' | '\u{1100}'..='\u{11ff}' | '\u{3130}'..='\u{318f}' => Script::Hangul,
        c if c.is_alphanumeric() => Script::Spaced,
        _ => Script::Gap,
    }
}

/// Whether `text` holds a letter of Chinese, Japanese or Korean.
fn has_cjk(text: &str) -> bool {
    // All of them take three bytes or four, from U+1100 on.
    text.bytes().any(|b| b >= 0xe1)
        && text.chars().any(|c| !matches!(script(c), Script::Spaced | Script::Gap))
}

/// A pair of characters (or a word between spaces in those scripts): it
/// matches exactly or not at all, as the word vectors know only the script.
pub fn exact(word: &str) -> bool {
    word.chars().next().is_some_and(|c| c >= '\u{1100}' && !matches!(script(c), Script::Spaced | Script::Gap))
}

fn lists() -> &'static HashMap<&'static str, Vec<(Lang, bool)>> {
    static S: OnceLock<HashMap<&'static str, Vec<(Lang, bool)>>> = OnceLock::new();
    S.get_or_init(|| {
        let mut out: HashMap<&str, Vec<(Lang, bool)>> = HashMap::new();
        let too: HashSet<&str> = ENGLISH_TOO.split_whitespace().collect();
        for (lang, own, shared) in LATIN {
            for (list, tells) in [(own, true), (shared, false)] {
                for w in list.split_whitespace() {
                    // An English function word tells nothing, wherever it is listed.
                    out.entry(w)
                        .or_default()
                        .push((*lang, tells && !too.contains(w) && !crate::text::is_stopword(w)));
                }
            }
        }
        for (lang, words) in ASKING {
            for w in words.split_whitespace() {
                out.entry(w).or_default().push((*lang, false));
            }
        }
        for w in RUSSIAN.split_whitespace() {
            out.entry(w).or_default().push((Lang::Ru, true));
        }
        out
    })
}

/// The language `text` is written in, if it is one of `Lang` and not English.
pub fn of(text: &str) -> Option<Lang> {
    let text = &*composed(text);
    let mut n = [0usize; 5];
    if text.bytes().any(|b| b >= 0xd0) {
        for c in text.chars() {
            match script(c) {
                Script::Han => n[0] += 1,
                Script::Hiragana | Script::Katakana => n[1] += 1,
                Script::Hangul => n[2] += 1,
                Script::Spaced if ('\u{0400}'..='\u{052f}').contains(&c) => n[3] += 1,
                Script::Spaced if c.is_alphabetic() => n[4] += 1,
                _ => {}
            }
        }
        // A character says about as much as three letters: an English
        // sentence about "小红书" is English, a Chinese one about "GitHub
        // Actions" Chinese.
        let cjk = 3 * (n[0] + n[1] + n[2]);
        if cjk > 0 && cjk >= n[4].min(60) / 2 {
            return Some(match (n[2] > n[0] + n[1], n[1] > 0) {
                (true, _) => Lang::Ko,
                (_, true) => Lang::Ja,
                _ => Lang::Zh,
            });
        }
        if n[3] > 0 && 2 * n[3] >= n[4] {
            return Some(Lang::Ru);
        }
    }
    latin(&text.to_lowercase())
}

/// The Latin-script language whose function words `lower` holds: at least
/// two different ones, or one with a letter English lacks, more than any
/// other language has, and more than the English ones.
fn latin(lower: &str) -> Option<Lang> {
    let lists = lists();
    let mut seen: HashSet<&str> = HashSet::new();
    let mut votes: HashMap<Lang, (usize, usize)> = HashMap::new();
    let (mut english, mut foreign) = (0, false);
    for w in lower.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()) {
        foreign |= !w.is_ascii();
        if !seen.insert(w) {
            continue;
        }
        let of = lists.get(w);
        for (lang, tells) in of.into_iter().flatten() {
            let v = votes.entry(*lang).or_default();
            v.0 += usize::from(*tells && w.len() > 1);
            v.1 += 1;
        }
        // "die", "was" and "in" are no evidence of English beside German.
        english += usize::from(of.is_none() && w.len() > 1 && crate::text::is_stopword(w));
    }
    let (lang, (tells, _)) = votes.into_iter().max_by_key(|(l, v)| (*v, std::cmp::Reverse(*l as u8)))?;
    let enough = tells >= 2 || tells == 1 && foreign;
    (enough && tells > english).then_some(lang)
}

/// For languages in a script the English models do not read: the share of a
/// question's words (by rarity, `Candidate::cov`) from which a memory answers
/// it. To the reranker any two texts in such a script are about each other, so
/// words alone decide. `None` where the models read enough to rank: there
/// words only decide whether the prompt hook speaks (`hook`).
pub fn need(lang: Lang) -> Option<f32> {
    match lang {
        Lang::Zh | Lang::Ja | Lang::Ko | Lang::Ru => Some(0.13),
        Lang::De | Lang::Es | Lang::Fr | Lang::It | Lang::Pt => None,
    }
}

/// From which share of a prompt's words, held in words that tell something
/// (`Candidate::telling`), the prompt hook shows a memory; `None` for a
/// language whose hook works as for English. By the reranker alone it spoke on
/// nine unrelated prompts in ten. The more memories there are, the more
/// chances for one to share words with anything, so the share goes up with
/// their number. Picked in eval/lang, at 30 to 1,000 memories.
pub fn hook(lang: Lang, memories: usize) -> Option<f32> {
    let at_60: Option<f32> = match lang {
        Lang::Zh | Lang::Ko => Some(0.11),
        Lang::De | Lang::Es | Lang::It => Some(0.12),
        Lang::Fr => Some(0.13),
        Lang::Pt => Some(0.14),
        // At 0.14 and 0.12 these two missed the rule of eval/lang: Japanese spoke
        // on more unrelated prompts than before, Russian found no more.
        Lang::Ja | Lang::Ru => None,
    };
    at_60.map(|c| c + 0.06 * (memories.clamp(15, 20_000) as f32 / 60.0).log10())
}

/// How far below the best match another one still comes along, in `cov`.
pub const MARGIN: f32 = 0.15;

/// What all of a question's words in a memory are worth beside the encoders'
/// cosine, whose spread over a store is about 0.02.
pub const WORDS: f32 = 0.2;

/// Whether the user speaks of themselves (`engine::about_user`).
pub fn first_person(lang: Lang, text: &str) -> bool {
    let words = match lang {
        Lang::Zh => return text.replace("我们", "").contains('我'),
        Lang::Ja => return ["私", "僕", "俺", "自分", "わたし", "ぼく"].iter().any(|w| text.contains(w)),
        Lang::Ko => "나 난 내 내가 나는 나의 나한테 나를 저 전 제 제가 저는 저의 저를 저한테",
        Lang::De => "ich mich mir mein meine meiner meinem meinen meines",
        Lang::Es => "yo me mi mis mí mío mía conmigo",
        Lang::Fr => "je j me m moi mon ma mes",
        Lang::It => "io mi mio mia miei mie me",
        Lang::Pt => "eu me mim meu minha meus minhas comigo",
        Lang::Ru => "я мне меня мной мой моя мои мое моё моего моей моих моим мою",
    };
    let lower = text.to_lowercase();
    lower.split(|c: char| !c.is_alphanumeric()).any(|w| words.split(' ').any(|x| x == w))
}

fn stemmer(lang: Lang) -> Option<&'static Stemmer> {
    static S: OnceLock<HashMap<Lang, Stemmer>> = OnceLock::new();
    let of = |l| {
        Some(match l {
            Lang::De => Algorithm::German,
            Lang::Es => Algorithm::Spanish,
            Lang::Fr => Algorithm::French,
            Lang::It => Algorithm::Italian,
            Lang::Pt => Algorithm::Portuguese,
            Lang::Ru => Algorithm::Russian,
            _ => return None,
        })
    };
    S.get_or_init(|| {
        [Lang::De, Lang::Es, Lang::Fr, Lang::It, Lang::Pt, Lang::Ru]
            .into_iter()
            .filter_map(|l| Some((l, Stemmer::create(of(l)?))))
            .collect()
    })
    .get(&lang)
}

/// `w` in lower case without the accents of Latin letters, "ß" as "ss", "ё"
/// as "е", and full-width letters as plain ones.
fn fold(w: &str) -> String {
    if w.is_ascii() {
        return w.to_string();
    }
    let mut out = String::with_capacity(w.len());
    for c in w.chars() {
        match c {
            'à'..='å' | 'ā' | 'ă' | 'ą' => out.push('a'),
            'ç' | 'ć' | 'č' => out.push('c'),
            'è'..='ë' | 'ē' | 'ė' | 'ę' | 'ě' => out.push('e'),
            'ì'..='ï' | 'ī' | 'ı' => out.push('i'),
            'ñ' | 'ń' | 'ň' => out.push('n'),
            'ò'..='ö' | 'ø' | 'ō' | 'ő' => out.push('o'),
            'ù'..='ü' | 'ū' | 'ů' | 'ű' => out.push('u'),
            'ý' | 'ÿ' => out.push('y'),
            'ß' => out.push_str("ss"),
            'œ' => out.push_str("oe"),
            'æ' => out.push_str("ae"),
            'ё' => out.push('е'),
            '\u{ff10}'..='\u{ff19}' | '\u{ff41}'..='\u{ff5a}' => {
                out.push(char::from_u32(c as u32 - 0xfee0).unwrap_or(c));
            }
            _ => out.push(c),
        }
    }
    out
}

/// Letters followed by an accent of its own ("e" and U+0301, as macOS writes
/// file names) as one: otherwise the accent, which is no letter, would end
/// the word.
fn composed(text: &str) -> std::borrow::Cow<'_, str> {
    const PAIRS: [(char, &str, &str); 9] = [
        ('\u{0300}', "aeiouAEIOU", "àèìòùÀÈÌÒÙ"),
        ('\u{0301}', "aeiouyAEIOUY", "áéíóúýÁÉÍÓÚÝ"),
        ('\u{0302}', "aeiouAEIOU", "âêîôûÂÊÎÔÛ"),
        ('\u{0303}', "anoANO", "ãñõÃÑÕ"),
        ('\u{0308}', "aeiouyAEIOUеЕ", "äëïöüÿÄËÏÖÜёЁ"),
        ('\u{0306}', "иИ", "йЙ"),
        ('\u{0327}', "cC", "çÇ"),
        (
            '\u{3099}',
            "かきくけこさしすせそたちつてとはひふへほカキクケコサシスセソタチツテトハヒフヘホウ",
            "がぎぐげござじずぜぞだぢづでどばびぶべぼガギグゲゴザジズゼゾダヂヅデドバビブベボヴ",
        ),
        ('\u{309a}', "はひふへほハヒフヘホ", "ぱぴぷぺぽパピプペポ"),
    ];
    let mark = |c: char| ('\u{0300}'..='\u{036f}').contains(&c) || matches!(c, '\u{3099}' | '\u{309a}');
    if text.is_ascii() || !text.chars().any(mark) {
        return text.into();
    }
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let one = PAIRS.iter().find(|p| p.0 == c).and_then(|(_, bare, whole)| {
            let last = out.chars().next_back()?;
            whole.chars().nth(bare.chars().position(|b| b == last)?)
        });
        match one {
            Some(w) => {
                out.pop();
                out.push(w);
            }
            None if mark(c) => {}
            None => out.push(c),
        }
    }
    out.into()
}

/// Content words of a text that is not English, as `text::tokens` gives them:
/// (lowercase surface, stem), in order, with repeats. `None` for English.
pub fn tokens(text: &str) -> Option<Vec<(String, String)>> {
    let whole = composed(text);
    let cjk = has_cjk(&whole);
    let lang = of(&whole);
    if !cjk && lang.is_none() {
        return None;
    }
    let mut out: Vec<(String, String)> = Vec::new();
    let mut run = String::new();
    let mut kind = Script::Gap;
    for c in whole.chars().chain([' ']) {
        let s = script(c);
        if s != kind {
            flush(&run, kind, lang, &mut out);
            run.clear();
            kind = s;
        }
        run.push(c);
    }
    Some(out)
}

fn flush(run: &str, kind: Script, lang: Option<Lang>, out: &mut Vec<(String, String)>) {
    match kind {
        Script::Gap => {}
        Script::Spaced => {
            let w = run.to_lowercase();
            let listed =
                lang.is_some_and(|l| lists().get(w.as_str()).is_some_and(|v| v.iter().any(|x| x.0 == l)));
            if listed || crate::text::is_stopword(&w) {
                return;
            }
            // Typed without its accent, the stemmer would not know the ending.
            let w = match w.strip_suffix("cion").or(w.strip_suffix("sion")) {
                Some(r) if lang == Some(Lang::Es) => {
                    format!("{r}{}", if w.ends_with("cion") { "ción" } else { "sión" })
                }
                _ => w,
            };
            let stem = match lang.and_then(stemmer) {
                // Russian words change inside, and five letters tell them apart.
                Some(s) if lang == Some(Lang::Ru) => fold(&s.stem(&w)).chars().take(5).collect(),
                Some(s) => fold(&s.stem(&w)),
                None => crate::text::stem(&fold(&w)),
            };
            out.push((w, stem));
        }
        // A loanword is one word: "データベース".
        Script::Katakana => out.push((run.to_string(), run.trim_end_matches('ー').to_string())),
        // Endings and particles; a word written in them alone is rare here.
        Script::Hiragana => {}
        Script::Han if lang == Some(Lang::Zh) => {
            let mut from = 0;
            let mut at = 0;
            while at < run.len() {
                let rest = &run[at..];
                if let Some(f) = CHINESE.iter().find(|f| rest.starts_with(**f)) {
                    pairs(&run[from..at], out);
                    at += f.len();
                    from = at;
                } else {
                    at += rest.chars().next().map_or(1, char::len_utf8);
                }
            }
            pairs(&run[from..], out);
        }
        Script::Han if JAPANESE.contains(&run) => {}
        Script::Han => pairs(run, out),
        Script::Hangul => {
            if KOREAN.contains(&run) || KOREAN_ENDS.contains(&run) {
                return;
            }
            let cut = KOREAN_ENDS
                .iter()
                .filter_map(|e| run.strip_suffix(e))
                .find(|r| r.chars().count() >= 2)
                .unwrap_or(run);
            if !KOREAN.contains(&cut) {
                pairs(cut, out);
            }
        }
    }
}

/// What the words of a list become in a text of that language.
pub fn stems(lang: Lang, listed: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut run = String::new();
    let mut kind = Script::Gap;
    for c in listed.chars().chain([' ']) {
        let s = script(c);
        if s != kind {
            flush(&run, kind, Some(lang), &mut out);
            run.clear();
            kind = s;
        }
        run.push(c);
    }
    out.into_iter().map(|(_, stem)| stem).collect()
}

/// Every two characters next to each other; one alone stays one.
fn pairs(run: &str, out: &mut Vec<(String, String)>) {
    let c: Vec<char> = run.chars().collect();
    match c.len() {
        0 => {}
        1 => out.push((run.to_string(), run.to_string())),
        _ => out.extend(c.windows(2).map(|p| {
            let p: String = p.iter().collect();
            (p.clone(), p)
        })),
    }
}

/// How many words `text` has, for limits that keep out remarks too short to
/// mean anything ("ok", "go on"): two characters count as one word where
/// words are not separated.
pub fn word_count(text: &str) -> usize {
    if !has_cjk(text) {
        return text.split_whitespace().count();
    }
    text.split_whitespace()
        .map(|w| {
            let n = w.chars().filter(|c| !matches!(script(*c), Script::Spaced | Script::Gap)).count();
            let spaced = w.split(|c| script(c) != Script::Spaced).filter(|s| !s.is_empty()).count();
            (n.div_ceil(2) + spaced).max(1)
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stems(t: &str) -> Vec<String> {
        crate::text::terms(t)
    }

    #[test]
    fn tells_the_language() {
        for (t, l) in [
            ("我们的部署在星期五冻结", Some(Lang::Zh)),
            ("支付服务使用 PostgreSQL 15 和 Redis", Some(Lang::Zh)),
            ("本番デプロイは金曜に止まる", Some(Lang::Ja)),
            ("우리 팀은 금요일에 배포하지 않는다", Some(Lang::Ko)),
            ("Wir deployen freitags nicht", Some(Lang::De)),
            ("Welche Datenbank nutzen wir?", Some(Lang::De)),
            ("¿Qué base de datos usamos?", Some(Lang::Es)),
            ("Quelle base de données utilisons-nous ?", Some(Lang::Fr)),
            ("Quale database usiamo per gli ordini?", Some(Lang::It)),
            ("Qual banco de dados usamos nos pedidos?", Some(Lang::Pt)),
            ("Какую базу данных мы используем?", Some(Lang::Ru)),
            ("What database do we use?", None),
            ("The app is called 小红书 and it is popular in China", None),
            ("Deploy to São Paulo, not to Las Vegas", None),
            ("User's café is in the Rue de la Paix in Paris", None),
            ("die on error; do not retry in an hour", None),
            ("cargo test --all", None),
            ("", None),
        ] {
            assert_eq!(of(t), l, "{t}");
        }
    }

    /// English is read as it always was: nothing in the English files of this
    /// repository is taken for another language.
    #[test]
    fn english_stays_english() {
        fn strings(v: &serde_json::Value, out: &mut Vec<String>) {
            match v {
                serde_json::Value::String(s) => out.push(s.clone()),
                serde_json::Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
                serde_json::Value::Object(o) => o.values().for_each(|x| strings(x, out)),
                _ => {}
            }
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut all = Vec::new();
        for f in [
            "eval/dataset.json",
            "eval/dev_dataset.json",
            "eval/ask2/setC.json",
            "eval/encoders3/setF.json",
            "eval/whose/setG.json",
            "eval/also/setH.json",
        ] {
            let text = std::fs::read_to_string(root.join(f)).unwrap();
            strings(&serde_json::from_str(&text).unwrap(), &mut all);
        }
        for f in
            ["README.md", "CHANGELOG.md", "docs/how-it-works.md", "docs/benchmarks.md", "docs/comparison.md"]
        {
            all.extend(std::fs::read_to_string(root.join(f)).unwrap().lines().map(str::to_string));
        }
        assert!(all.len() > 3000, "{}", all.len());
        let wrong: Vec<_> = all.iter().filter_map(|t| of(t).map(|l| (l, t))).collect();
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn words_of_scripts_without_spaces_are_pairs() {
        assert_eq!(stems("我们的部署流程在哪里"), ["部署", "署流", "流程"]);
        assert_eq!(stems("データベースの移行はAlembicで書く"), ["データベース", "移行", "alemb"]);
        assert_eq!(stems("데이터베이스는 어디에 있나요"), ["데이", "이터", "터베", "베이", "이스"]);
        // The same word with another particle.
        assert_eq!(stems("배포를"), stems("배포는"));
    }

    #[test]
    fn words_of_other_languages_are_stemmed_and_folded() {
        assert_eq!(stems("Wir nutzen die Datenbank für Bestellungen"), ["datenbank", "bestell"]);
        assert_eq!(stems("la configuración de los servicios"), stems("las configuraciones del servicio"));
        // An accent of its own, as macOS writes file names.
        assert_eq!(
            stems("la configuracio\u{301}n de los servicios"),
            stems("la configuración de los servicios")
        );
        assert_eq!(stems("Мы используем базу данных"), stems("в базе данных"));
    }

    #[test]
    fn counts_words_without_spaces() {
        assert_eq!(word_count("go on"), 2);
        assert_eq!(word_count("Why does the build fail?"), 5);
        assert!(word_count("好的") < 3);
        assert!(word_count("生产数据库在哪里？") >= 3);
        assert!(word_count("배포 해줘") >= 2);
    }
}
