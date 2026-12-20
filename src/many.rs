//! Questions whose answer is spread over several memories: counts ("how
//! many weddings did I attend this year?"), totals ("how much did I spend on
//! the bike in total?"), lists ("which countries have I visited?"),
//! frequencies ("how often do I go climbing?") and differences ("how much
//! more did I raise than my goal?"). One memory rarely answers them, so
//! recall returns more, from different sessions.
//!
//! Fixed patterns on the question's words, no model.

/// Whether `query` asks for something only several memories together answer.
pub fn wants_many(query: &str) -> bool {
    let lower = query.to_lowercase();
    let w: Vec<&str> =
        lower.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|w| !w.is_empty()).collect();
    let has = |x: &str| w.contains(&x);
    let pair = |a: &str, b: &str| w.windows(2).any(|p| p[0] == a && p[1] == b);
    // "How many days ago did I ...?" asks for one event's date.
    if has("ago") {
        return false;
    }
    pair("how", "many")
        || pair("how", "much")
        || pair("how", "often")
        || pair("how", "frequently")
        || pair("number", "of")
        || pair("all", "the")
        || pair("every", "time")
        || pair("each", "time")
        || pair("so", "far")
        || ["total", "altogether", "combined", "list"].iter().any(|x| has(x))
        // "which cities have I visited?", "what restaurants have I tried?"
        || (has("which") || has("what")) && pair("have", "i") && plural_after_wh(&w)
}

/// "which/what <noun>s ...": the word after the question word is a plural.
fn plural_after_wh(w: &[&str]) -> bool {
    w.windows(2).any(|p| {
        matches!(p[0], "which" | "what")
            && p[1].len() > 3
            && p[1].ends_with('s')
            && !p[1].ends_with("ss")
            && !matches!(p[1], "was" | "does" | "has" | "is" | "this" | "its")
    })
}

#[cfg(test)]
mod tests {
    use super::wants_many;

    #[test]
    fn counts_totals_lists_and_frequencies_want_many() {
        for q in [
            "How many items of clothing do I need to pick up or return from a store?",
            "How much total money have I spent on bike-related expenses since the start of the year?",
            "What is the total distance I covered in my four road trips?",
            "How often do I attend yoga classes?",
            "Which countries have I visited?",
            "What restaurants have I tried in Lisbon?",
            "how many services does the backend run",
            "List every migration we ran this month",
            "What are all the feature flags we turned on so far?",
            "How much more did I raise than my initial goal?",
        ] {
            assert!(wants_many(q), "{q}");
        }
    }

    #[test]
    fn single_facts_do_not() {
        for q in [
            "What is my dog's name?",
            "Which database does the project use?",
            "How many days ago did I meet Emma?",
            "When did I submit my research paper?",
            "What was the airline that I flew with on Valentine's day?",
            "What did we decide last week?",
            "Which did I do first, the workshop or the trip?",
            "What port does the API listen on?",
            "which test runner has this project used",
        ] {
            assert!(!wants_many(q), "{q}");
        }
    }
}
