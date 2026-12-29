#[cfg(target_os = "linux")]
mod alloc;
mod cancel;
mod commands;
mod contain;
mod home;
mod ide;
mod index;
mod launcher;
mod modules;
#[cfg(unix)]
mod path_posix;
mod path_windows;
mod script;
mod sshsig;
mod symbols;
mod telemetry;
mod consent;
mod tools;
mod updater;
mod version;

fn main() {
    #[cfg(target_os = "linux")]
    alloc::use_in_c();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = commands::run(
        &args,
        &mut std::io::stdin().lock(),
        &mut std::io::stdout(),
        &mut std::io::stderr(),
    );
    std::process::exit(code);
}
