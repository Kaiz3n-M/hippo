//! `hippo-mem demo`: what hippo does, on a store that is gone afterwards.

use crate::engine::{Engine, Expiry};
use crate::mcp;
use anyhow::Result;

const NS: &str = "demo";

/// `engine` is in memory; `meaning`: it has the models.
pub fn run(mut engine: Engine, meaning: bool) -> Result<()> {
    // As the hook on each prompt: what passes, or nothing.
    engine.params.close = false;
    println!("hippo-mem demo: a throwaway store. Your own memories are not read or changed.");
    if !meaning {
        println!(
            "(The search models are not in use, `hippo-mem setup` fetches them: this run matches words only.)"
        );
    }

    println!("\n1. Saving what you tell your agent");
    for (text, key) in [
        ("We use pnpm for this project, never npm.", None),
        ("The staging database listens on port 5433.", None),
        ("We deploy on Tuesdays.", Some("deploy.day")),
    ] {
        let o = engine.remember_until(NS, text, key, &[], None, &Expiry::default())?;
        println!("   saved #{}  {text}", o.id);
    }

    let how = if meaning { "asked in other words" } else { "asked again" };
    println!("\n2. Weeks later, {how}");
    ask(&mut engine, "Which package manager should I use?")?;
    ask(&mut engine, "What port is the staging DB on?")?;

    println!("\n3. A fact changes");
    let text = "We deploy on Thursdays now.";
    let o = engine.remember_until(NS, text, Some("deploy.day"), &[], None, &Expiry::default())?;
    println!("   saved #{}  {text}  (replaces #{})", o.id, o.superseded.first().copied().unwrap_or(0));
    ask(&mut engine, "Which day do we deploy?")?;

    println!("\n4. Nothing fits");
    ask(&mut engine, "Write a haiku about autumn leaves")?;

    let hippo = crate::onboard::command_name();
    println!(
        "\nTo begin for real:\n    \
         {hippo} setup       set up your agents\n    \
         {hippo} import      take in the notes you already have (run it in a project)\n    \
         {hippo} ui --open   see what is stored"
    );
    Ok(())
}

fn ask(engine: &mut Engine, question: &str) -> Result<()> {
    println!("   you:   {question}");
    let hits = engine.recall(&[NS], question, 1)?;
    match hits.first() {
        Some(h) => println!("   hippo: {}", mcp::line(&h.memory)),
        None => println!("   hippo: (silent: nothing stored is about this)"),
    }
    Ok(())
}
