//let mut time = 0; has to come above the while loop so time actually exists before while checks it
fn main() {
    //nothing useful
    kill();
    revive();
}
fn kill() {
    let what = "Evidence";

    if what == "Evidence" {
        println!("Concrete {what}");
    } else if what != "Evidence" {
        println!("Proof of {what}");
    }else {
        println!("scapegoat");
    }
}

fn revive() {
    if kill() == kill() {
        println!("Cage");
        
    }
    
}
