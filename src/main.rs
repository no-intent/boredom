//let mut time = 0; has to come above the while loop so time actually exists before while checks it
fn main() {
    let mut time = 0;

    while time < 10 {
        bargain();
        time += 1;
    }

    println!("What is this, Illusion?");
    println!("No,This is time endless Looped time");

    while time < 100 {
        bargain();
        time += 1;
    }
}

fn bargain() {
    println!("Dormammu i've come to bargain");
    println!("You've come to die,your world is now my world like all worlds");
}

