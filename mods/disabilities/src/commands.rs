use super::*;
use mod_api::{
    Command, CommandArgumentValue as Arg, CommandSource, RegisterCommandsEvent, RunModCommandEvent,
};

pub fn register(event: &mut RegisterCommandsEvent<'_>) {
    for root in ["disability", "dis"] {
        for usage in [
            "give <players:players> <name:word>",
            "remove <players:players> <name:word>",
            "next [players:players]",
            "list [players:players]",
            "reset",
            "timer off",
            "timer <minutes:number>",
        ] {
            event
                .commands
                .push(Command::op(&format!("{root} {usage}"), 2));
        }
    }
}

fn feedback(host: &mut dyn ServerHost, text: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(text.into()));
}

pub fn execute(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let cmd = &event.command;
    if !matches!(
        cmd.literals.first().map(String::as_str),
        Some("dis" | "disability")
    ) {
        return Flow::Continue;
    }
    let Some(action) = cmd.literals.get(1).map(String::as_str) else {
        return Flow::Continue;
    };
    if matches!(action, "timer" | "reset") {
        let mut clock = run::CLOCK.lock().unwrap().unwrap_or_default();
        let reply = if action == "reset" {
            clock.remaining = clock.interval;
            clock.generation = clock.generation.wrapping_add(1);
            "Run reset.".to_owned()
        } else if cmd.literals.get(2).is_some_and(|s| s == "off") {
            clock.enabled = false;
            "Timer off.".to_owned()
        } else if let Some(Arg::Number(minutes)) = cmd.argument("minutes") {
            if !clock.set_minutes(*minutes) {
                feedback(host, "Choose an interval from 0.05 to 720 minutes.");
                return Flow::Cancel;
            }
            format!("Timer set to {minutes} min.")
        } else {
            return Flow::Continue;
        };
        update_clock(host, clock);
        feedback(host, reply);
        return Flow::Cancel;
    }
    let targets = match cmd.argument("players") {
        Some(Arg::Players(players)) => players.clone(),
        None if action == "next" => host.players().server_players(),
        None if action == "list" => match event.source {
            CommandSource::Player { player, .. } => vec![*player],
            _ => {
                feedback(host, "Specify a player.");
                return Flow::Cancel;
            }
        },
        _ => return Flow::Continue,
    };
    let choice = match cmd.argument("name") {
        Some(Arg::String(key)) => key.to_ascii_lowercase(),
        _ => String::from("random"),
    };
    let index = CONDITIONS.iter().position(|c| c.id == choice);
    if index.is_none() && !matches!(choice.as_str(), "random" | "all") {
        feedback(host, format!("Unknown disability: {choice}"));
        return Flow::Cancel;
    }
    for p in targets {
        let id = p.uuid();
        let Some(mut s) = state_for(host, id) else {
            continue;
        };
        if action == "list" {
            let names: Vec<_> = (0..CONDITIONS.len())
                .filter(|&i| s.has(i))
                .map(|i| s.title(i))
                .collect();
            feedback(
                host,
                format!(
                    "{}: {}",
                    s.name,
                    if names.is_empty() {
                        "none".to_owned()
                    } else {
                        names.join(", ")
                    }
                ),
            );
            continue;
        }
        let old = s.mask;
        let mut added = None;
        match (action, choice.as_str(), index) {
            ("give", "all", _) => s.mask = (1 << CONDITIONS.len()) - 1,
            ("remove", "all", _) => s.mask = 0,
            ("give" | "next", "random", _) => added = s.grant(),
            ("remove", "random", _) => s.remove_random(),
            ("give", _, Some(i)) if !s.has(i) => {
                s.mask |= 1 << i;
                added = Some(i);
            }
            ("give", _, Some(_)) => {}
            ("remove", _, Some(i)) => s.mask &= !(1 << i),
            _ => return Flow::Continue,
        }
        if let Some(i) = added.filter(|_| !s.has(29)) {
            say(host, id, format!("+ {}", s.title(i)));
        }
        let reply = format!("{}: {} active", s.name, s.mask.count_ones());
        if old != s.mask {
            commit_change(host, id, s, old);
        }
        feedback(host, reply);
    }
    Flow::Cancel
}
