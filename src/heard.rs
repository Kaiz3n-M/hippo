//! `capture` for messages in other languages: lasting statements picked out
//! by fixed phrases, as careful as the English rules. A sentence is kept
//!
//! - when the user asks for it to be remembered ("merk dir, dass ..."), or
//!   says from when on it holds ("ab jetzt ...");
//! - or when it speaks of the user or the project ("ich", "bei uns") and says
//!   that it is a habit, a preference or a rule ("immer", "nie", "lieber").
//!
//! Questions and anything about the moment ("heute", "dieser Fehler") are
//! left out. It is kept in the user's own words, as nothing here can turn
//! "ich" into "the user" safely.

use crate::capture::{Fact, Scope};
use crate::lang::{self, Lang};
use regex::Regex;
use std::sync::OnceLock;

/// What tells a lasting statement in one language. Patterns are searched for
/// in the sentence in lower case.
struct Rules {
    lang: Lang,
    /// A request to remember, or since when a rule holds: enough by itself.
    asked: &'static str,
    /// Such a request with nothing of the fact in it, cut from the start.
    lead: &'static str,
    /// The user or the project is spoken of.
    ours: &'static str,
    /// The user alone: kept for every project.
    mine: &'static str,
    /// A habit, a preference, a rule.
    lasting: &'static str,
    /// About the moment, a wish for now, or what was just done.
    passing: &'static str,
}

#[rustfmt::skip]
const RULES: &[Rules] = &[
    Rules {
        lang: Lang::De,
        asked: r"^(bitte )?(merk(e)? dir|denk (bitte )?(immer )?(daran|dran)|vergiss nicht|behalt(e)? (bitte )?im (kopf|hinterkopf)|notier(e)? dir)\b|\b(ab jetzt|ab sofort|von jetzt an|von nun an|in zukunft|künftig)\b|\bmerk dir das\b",
        lead: r"^(bitte )?(merk(e)? dir|vergiss nicht|notier(e)? dir)( bitte)?( mal)?[,:]? *(dass )?",
        ours: r"\b(ich|wir|uns|mir|unser\w*|mein\w*)\b|\b(in|bei) (diesem|dem) (projekt|repo)\b",
        mine: r"\b(ich|mir|mein\w*)\b",
        lasting: r"\b(immer|nie|niemals|grundsätzlich|ausschließlich|prinzipiell|normalerweise|meistens|feste regel|bevorzuge|lieber|zuständig|verantwortlich|vegetarier\w*|veganer\w*|allergi\w+)\b",
        passing: r"\b(heute|gerade|eben|jetzt noch|immer noch|noch immer|nochmal|gestern|morgen|diesmal|vielleicht|glaube|irgendwie|der fehler|dieser fehler|dieser test|der test|die funktion|diese funktion|kannst du|könntest du|lass uns)\b",
    },
    Rules {
        lang: Lang::Es,
        asked: r"^(por favor,? )?(recuerda|acuérdate|apunta|anota|guarda esto|ten en cuenta|no olvides|que conste)\b|\b(de ahora en adelante|a partir de ahora|de aquí en adelante|en adelante)\b",
        lead: r"^(por favor,? )?(recuerda|acuérdate de|apunta|anota|guarda esto|ten en cuenta|no olvides|que conste)[,:]? *(que )?",
        ours: r"\b(yo|me|mi|mis|nosotros|nos|nuestr\w+|prefiero|uso|usamos|soy|somos|trabajo|trabajamos|tengo|tenemos|suelo|\w+amos|\w+emos)\b|\ben est[ea] (proyecto|repo)\b",
        mine: r"\b(yo|me|mi|mis|prefiero|uso|soy|trabajo|tengo|suelo)\b",
        lasting: r"\b(siempre|nunca|jamás|prefiero|suelo|norma|regla|uso|usamos|normalmente|celíac\w+|vegetarian\w+|vegan\w+|alérgic\w+|alergia|se llama)\b",
        passing: r"\b(hoy|ahora mismo|ayer|mañana|esta (tarde|mañana|noche|vez)|vuelve a|otra vez|de nuevo|creo que|quizá\w*|vamos a|voy a|este (error|test|bug|fallo)|esta (función|solución|variable)|el error|puedes|podrías)\b",
    },
    Rules {
        lang: Lang::Fr,
        asked: r"^(s'il te plaît,? )?(retiens|souviens-toi|rappelle-toi|note bien|n'oublie pas|garde en tête)\b|\b(à partir de maintenant|désormais|dorénavant|à l'avenir)\b|\bgarde ça en tête\b",
        lead: r"^(s'il te plaît,? )?(retiens|souviens-toi|rappelle-toi|note bien|n'oublie pas|garde en tête)( bien)?[,:]? *(que |qu')?",
        ours: r"\b(je|j|moi|mon|ma|mes|on|nous|notre|nos|chez nous)\b|\b(sur|dans) ce (projet|repo|dépôt)\b",
        mine: r"\b(je|j|moi|mon|ma|mes)\b",
        lasting: r"\b(toujours|jamais|préfère|règle|d'habitude|habituellement|uniquement|végétarien\w*|végan\w*|allergi\w+|systématiquement)\b",
        passing: r"\b(aujourd'hui|hier|demain|ce (matin|soir|test|bug)|cet après-midi|cette (fois|fonction|erreur|variable|version)|encore une fois|de nouveau|toujours pas|je crois|je pense|peut-être|l'erreur|je vais|on va|tu peux|pourrais-tu)\b",
    },
    Rules {
        lang: Lang::It,
        asked: r"^(per favore,? )?(ricorda(ti)?|segnati|tieni (a mente|presente)|non dimenticare|appuntati)\b|\b(d'ora in poi|da ora in poi|da adesso in poi|in futuro)\b|\btieni(lo)? presente\b",
        lead: r"^(per favore,? )?(ricorda(ti)?|segnati|tieni (a mente|presente)|non dimenticare|appuntati)[,:]? *(che )?",
        ours: r"\b(io|mi|mio|mia|miei|mie|noi|ci|nostr\w+|preferisco|uso|usiamo|sono|lavoro|ho|abbiamo|da noi|\w+iamo)\b|\bin questo (progetto|repo)\b",
        mine: r"\b(io|mi|mio|mia|miei|mie|preferisco|uso|sono|lavoro|ho)\b",
        lasting: r"\b(sempre|mai|preferisco|regola|di solito|normalmente|uso|usiamo|solitamente|celiac\w+|vegetarian\w+|vegan\w+|allergic\w+|allergia|si chiama)\b",
        passing: r"\b(oggi|ieri|domani|stasera|stamattina|adesso|di nuovo|ancora una volta|questa volta|credo|penso|forse|secondo me|mi sa|quest[oa] (errore|test|bug|funzione|variabile)|quel(la)? (test|funzione)|puoi|potresti|proviamo|vorrei|voglio)\b",
    },
    Rules {
        lang: Lang::Pt,
        asked: r"^(por favor,? )?(lembr[ae]|lembre-se|guarda isso|guarde isso|anota( aí)?|anote|não esqueç\w+|tenha em mente)\b|\b(a partir de agora|daqui (pra|para) (a )?frente|de agora em diante)\b",
        lead: r"^(por favor,? )?(lembr[ae]|lembre-se|guarda isso|guarde isso|anota( aí)?|anote|não esqueç\w+|tenha em mente)[,:]? *((de )?que )?",
        ours: r"\b(eu|me|mim|meu|minha|meus|minhas|nós|nosso|nossa|a gente|aqui|prefiro|uso|usamos|sou|trabalho|tenho|temos|costumo|\w+amos|\w+emos)\b|\bneste (projeto|repo)\b",
        mine: r"\b(eu|me|mim|meu|minha|meus|minhas|prefiro|uso|sou|trabalho|tenho|costumo)\b",
        lasting: r"\b(sempre|nunca|jamais|prefiro|costumo|regra|uso|usamos|normalmente|celíac\w+|vegetarian\w+|vegan\w+|alérgic\w+|alergia|se chama)\b",
        passing: r"\b(hoje|ontem|amanhã|agora sim|de novo|dessa vez|desta vez|acho que|talvez|ess[ea] (erro|teste|bug|função|variável|refatoração)|est[ea] (erro|teste|bug|função)|versão anterior|será que|consegue|pode (ver|me)|vamos)\b",
    },
    Rules {
        lang: Lang::Ru,
        asked: r"^(пожалуйста,? )?(запомни|учти|имей в виду|не забывай|запиши себе)\b|\b(с этого момента|отныне|впредь|на будущее)\b",
        lead: r"^(пожалуйста,? )?(запомни|учти|имей в виду|не забывай|запиши себе)( на будущее)?[,:]? *(что )?",
        ours: r"\b(я|мне|меня|мой|моя|мои|моё|мы|нас|нам|наш\w*|у нас)\b|\bв этом (проекте|репозитории)\b",
        mine: r"\b(я|мне|меня|мой|моя|мои|моё)\b",
        lasting: r"\b(всегда|никогда|предпочитаю|обычно|только|правило|принято|везде|никаких|терпеть не могу|удобнее|отвечает|вегетариан\w+|веган\w*|аллерги\w+)\b",
        passing: r"\b(сегодня|вчера|завтра|сейчас|опять|снова|всё ещё|все еще|кажется|наверное|может быть|эт(от|а|у) (ошибк\w+|тест|баг|функци\w+)|в логе|в логах|давай|можешь|глянь|посмотри|не нравится|откати)\b",
    },
    Rules {
        lang: Lang::Zh,
        asked: r"^(请|麻烦|帮我)?(你)?(记住|记一下|记下|记得|别忘了|牢记)|记住了|(^|，|,)(以后|今后|从现在起|从今以后|往后)",
        lead: r"^(请|麻烦|帮我)?(你)?(记住|记一下|记下|记得|别忘了|牢记)[，,：: ]*",
        ours: r"我|咱|本项目|这个项目|本仓库|这个仓库|团队",
        mine: r"我([^们]|$)",
        lasting: r"一律|总是|从不|从来|永远|习惯|喜欢|偏好|规矩|规定|约定|固定|只用|不用|必须|不许|不能|禁止|归.{1,6}管|负责|过敏|吃素",
        passing: r"今天|明天|昨天|刚才|刚刚|这次|(^|[^从])现在|这个(函数|报错|测试|bug|错误)|这报错|帮我|看看|怎么|为什么|为啥|吗|是不是|能不能|觉得|先",
    },
    Rules {
        lang: Lang::Ja,
        asked: r"覚えておいて|覚えといて|記憶しておいて|(^|、)(今後|これから|以後|以降)(は|も|、|書く)|忘れないで",
        lead: r"^(覚えておいて|覚えといて|記憶しておいて)(ください|ほしいんだけど|ね)?[、。, ]*",
        ours: r"私|僕|俺|自分|うち|我々|このプロジェクト|このリポジトリ|チーム|好み|派",
        mine: r"私|僕|俺|自分|好み|派",
        lasting: r"必ず|いつも|常に|絶対|禁止|ルール|決まり|約束|好み|好き|苦手|派|固定|統一|アレルギー|ベジタリアン|担当|ことにして|しか使わ",
        passing: r"今日|明日|昨日|さっき|今の|今回|今は|このテスト|この関数|このエラー|かも|だろう|かな|っぽい|と思",
    },
    Rules {
        lang: Lang::Ko,
        asked: r"기억해 ?(둬|두세요|줘|주세요|두고)|앞으로(는|도)? |지금부터|잊지 ?(마|말)|명심해",
        lead: r"^기억해 ?(둬|두세요|줘|주세요)[,. ]*",
        ours: r"(^|[ ,])(나|저|난|전|내|제|나는|저는|내가|제가|우리|저희)( |는|은|가|도|,)|이 프로젝트|저희|우리",
        mine: r"(^|[ ,])(나|저|난|전|내|제|나는|저는|내가|제가)( |,)",
        lasting: r"항상|절대|무조건|언제나|늘 |규칙|원칙|방식이|좋아해|좋아하|선호|싫어|편해|만 (쓰|사용)|만 써|담당|알레르기|채식|불내증",
        passing: r"오늘|내일|어제|방금|아까|지금([^부]|$)|이번|이 (테스트|에러|함수|쿼리|버그)|여전히|같아|줄래|줄 수|찾아줘|봐줘|돌려놔|까\?",
    },
];

struct Compiled {
    lang: Lang,
    asked: Regex,
    lead: Regex,
    ours: Regex,
    mine: Regex,
    lasting: Regex,
    passing: Regex,
}

fn rules(lang: Lang) -> Option<&'static Compiled> {
    static S: OnceLock<Vec<OnceLock<Compiled>>> = OnceLock::new();
    let all = S.get_or_init(|| RULES.iter().map(|_| OnceLock::new()).collect());
    let i = RULES.iter().position(|r| r.lang == lang)?;
    // Only the one language a message is in: seven patterns take a moment.
    let c = all[i].get_or_init(|| {
        let r = &RULES[i];
        let re = |p: &str| Regex::new(p).expect("a pattern");
        Compiled {
            lang: r.lang,
            asked: re(r.asked),
            lead: re(r.lead),
            ours: re(r.ours),
            mine: re(r.mine),
            lasting: re(r.lasting),
            passing: re(r.passing),
        }
    });
    debug_assert_eq!(c.lang, lang);
    Some(c)
}

/// The lasting statements among `sentences`, at most `most`.
pub fn extract(lang: Lang, sentences: &[String], most: usize) -> Vec<Fact> {
    let Some(r) = rules(lang) else { return Vec::new() };
    let mut out: Vec<Fact> = Vec::new();
    for f in sentences.iter().filter_map(|s| fact(r, s)) {
        if !out.contains(&f) {
            out.push(f);
        }
        if out.len() == most {
            break;
        }
    }
    out
}

fn fact(r: &Compiled, sentence: &str) -> Option<Fact> {
    let s = sentence.trim();
    let lower = s.to_lowercase();
    let n = lang::word_count(s);
    if !(3..=45).contains(&n) || s.chars().count() > 240 || s.contains('`') || s.contains("://") {
        return None;
    }
    if s.ends_with(['?', '？', ':', '：']) || r.passing.is_match(&lower) {
        return None;
    }
    if !(r.asked.is_match(&lower) || r.ours.is_match(&lower) && r.lasting.is_match(&lower)) {
        return None;
    }
    let scope = if r.mine.is_match(&lower) { Scope::Global } else { Scope::Project };
    // The request itself is no part of the fact. Where lower case has other
    // lengths ("İ"), the sentence stays whole.
    let cut = r.lead.find(&lower).filter(|_| lower.len() == s.len()).map_or(0, |m| m.end());
    let text = s.get(cut..).unwrap_or(s).trim();
    if lang::word_count(text) < 3 {
        return None;
    }
    let mut c = text.chars();
    let text: String = c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default();
    Some(Fact { text, scope })
}
