use harness_remote::wire::{Fact, List};

fn line(fact: &Fact) -> String {
    let Fact {
        thread,
        title,
        agent,
        folder,
        mark,
        ..
    } = fact;
    let group = fact
        .group
        .map_or(String::new(), |id| format!(", group {id}"));
    let parent = fact
        .parent
        .map_or(String::new(), |id| format!(", under {id}"));
    format!("thread {thread} {mark:?} {title:?}, {agent} in {folder}{group}{parent}")
}

pub fn print(list: &List) {
    if list.whole {
        println!("the whole list, {} threads", list.facts.len());
    }
    for fact in &list.facts {
        println!("  {}", line(fact));
    }
    for gone in &list.gone {
        println!("  thread {gone} is gone");
    }
    for group in list.groups.iter().flatten() {
        println!("  group {} {:?}", group.id, group.name);
    }
    for folder in list.folders.iter().flatten() {
        println!("  folder {:?} {}", folder.name, folder.path);
    }
    for agent in list.agents.iter().flatten() {
        println!("  agent {} {:?}", agent.id, agent.name);
    }
}
