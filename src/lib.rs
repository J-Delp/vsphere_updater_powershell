use std::process::{Command, Stdio};
use std::io::{self, Read, Write};
use winapi::um::winbase;


pub struct UserConnection {
    pub server: String,
    pub username: String,
    pub password: String,
}

impl UserConnection {
    pub fn new_user_connection_cli() -> Self {
        let server = Self::get_input("Enter server name: ");
        let username = Self::get_input("Enter username: ");
        let password = Self::get_input("Enter password: ");

        UserConnection { 
            server, 
            username, 
            password 
        } 
    }

    pub fn new_user_connection(server: String, username: String, password: String) -> Self {
        UserConnection { 
            server, 
            username, 
            password 
        }
    }

    pub fn get_input(prompt: &str) -> String {
        print!("{prompt}");
        io::stdout().flush().unwrap();

        let mut buffer = String::new();
        io::stdin()
            .read_line(&mut buffer)
            .expect("Failed to read line");

        buffer.trim().to_string()
    }
}

pub fn strip_ansi_codes(input: &str) -> String {
    let ansi_regex = regex::Regex::new(r"\x1b\[[0-9;]*[a-zA-Z]").unwrap();
    ansi_regex.replace_all(input, "").to_string()
}

pub fn connect_to_vsphere(user: &UserConnection) -> Result<(String, String), Box<dyn std::error::Error>> {
    let ps_command = format!(
        "Connect-VIServer -server {} -user {} -password {}",
        user.server, user.username, user.password
    );

    let mut cmd_builder = Command::new("pwsh");
        
    cmd_builder.args(&[
            "-NoProfile",
            "-Command",
            &ps_command
        ])
            .stderr(Stdio::piped())
            .stdout(Stdio::piped());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd_builder.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd_builder.spawn()?;

    let mut stdout = String::new();
    let mut stderr = String::new();

    if let Some(mut out) = child.stdout.take() {
        out.read_to_string(&mut stdout)?;
    }
    
    if let Some(mut err) = child.stderr.take() {
        err.read_to_string(&mut stderr)?;
    }
    
    let status = child.wait()?;

    if !status.success() {
        return Err(format!("PowerShell command failed: {}", stderr).into());
    }

    let cleaned_stdout = strip_ansi_codes(&stdout);
    let cleaned_stderr = strip_ansi_codes(&stderr);
    
    Ok((cleaned_stdout, cleaned_stderr))
}
