// Offline child process used by the Rust integration tests. All data is synthetic.
use std::{env, fs, path::PathBuf, process, thread, time};
fn main() {
    let home = PathBuf::from(env::var_os("HOME").unwrap());
    let case = fs::read_to_string(home.join("scenario")).unwrap();
    let args = env::args().skip(1).collect::<Vec<_>>().join(" ");
    if case == "slow" {
        thread::sleep(time::Duration::from_secs(10));
    }
    match args.as_str() {
        "-c" if case == "fixture-db" => {
            let path = home.join(".gemini/antigravity-cli/conversations");
            fs::create_dir_all(&path).unwrap();
            fs::write(
                path.join("11111111-1111-4111-8111-111111111111.db"),
                fs::read(home.join("empty-fixture.db")).unwrap(),
            )
            .unwrap();
            // Coarse clocks can report the same timestamp for multiple writes.
            fs::OpenOptions::new()
                .write(true)
                .open(path.join("11111111-1111-4111-8111-111111111111.db"))
                .unwrap()
                .set_modified(time::UNIX_EPOCH + time::Duration::from_secs(1_700_000_000))
                .unwrap();
        }
        "-c" if case == "unchanged" => {}
        "login" => {}
        "login --status" => match case.as_str() {
            "signed-out" => process::exit(1),
            "invalid" => println!("account: @"),
            "other" => println!("Current user: second@example.org"),
            _ => println!("Logged in as <sample@example.org>"),
        },
        "usage --json" => match case.as_str() {
            "broken" | "other" => print!("{{"),
            "blank-plan" => println!(
                r#"{{"command":{{"data":{{"plan_tier":"  ","groups":[{{"buckets":[{{"id":"gemini-weekly","remaining_fraction":0.6}}]}}]}}}}}}"#
            ),
            "empty" => println!(r#"{{"command":{{"data":{{"groups":[]}}}}}}"#),
            "error" => process::exit(2),
            "large" => print!("{}", " ".repeat(2_000_001)),
            _ => println!(
                r#"{{"command":{{"data":{{"plan_tier":"Google AI Plus","groups":[{{"buckets":[{{"id":"gemini-weekly","remaining_fraction":0.5}}]}}]}}}}}}"#
            ),
        },
        _ => process::exit(3),
    }
}
