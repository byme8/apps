use super::{Asked, Shown, Stage, digits_in};
use crate::process::Process;

fn asked_again(stage: &mut Stage, phone: &mut Process) -> Shown<Asked> {
    let link = stage.link("")?;
    phone.say(&format!("pair {link}"))?;
    let asked = stage.asked()?;
    let digits = digits_in(&phone.wait("waiting", 5)?)?;
    stage.same(&digits, &asked)?;
    Ok(asked)
}

pub fn new_each_time(stage: &mut Stage) -> Shown {
    stage.title("The same key pairs, the way breaks at both ends, and it pairs again");
    let mut phone = stage.device("Twice")?;
    let first = asked_again(stage, &mut phone)?;
    stage.proxy.cut();
    stage.host.wait("question", 5)?;
    let second = asked_again(stage, &mut phone)?;

    stage.title("It calls with a new link while the question is still open");
    let mut again = stage.device("Twice")?;
    let third = asked_again(stage, &mut again)?;
    stage.host.wait("question", 5)?;
    phone.end();
    stage.yes(&second)?;
    stage.host.wait("let in: false", 5)?;
    stage.yes(&third)?;
    again.wait("live", 5)?;

    let is_same_key = first.key == second.key && second.key == third.key;
    let [first, second, third] = [first.digits, second.digits, third.digits];
    let are_new = first != second && second != third && first != third;
    stage.note(&format!(
        "one key: {is_same_key}, all digits new: {are_new}"
    ));
    if is_same_key && are_new {
        return Ok(());
    }
    Err("the digits did not change".into())
}
