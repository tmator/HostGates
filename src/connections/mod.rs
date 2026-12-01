pub mod embedded_rdp;
pub(crate) mod rdp_clipboard;
pub mod embedded_spice;
pub mod native;
pub mod rdp;
pub(crate) mod secret_file;
pub mod terminal;
pub mod vnc;
pub mod web;
use std::path::PathBuf;
pub fn find_program(names: &[&str]) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH")?;
    for name in names {
        for dir in std::env::split_paths(&paths) {
            if !dir.is_absolute() {
                continue;
            }
            let path = dir.join(name);
            if path.is_file() {
                return Some(path);
            }
            #[cfg(windows)]
            {
                let path = dir.join(format!("{name}.exe"));
                if path.is_file() {
                    return Some(path);
                }
            }
        }
    }
    None
}
pub fn ssh_arguments(s: &crate::models::SessionInput) -> crate::error::Result<Vec<String>> {
    ssh_arguments_with_legacy(s, false)
}
pub fn ssh_arguments_with_legacy(
    s: &crate::models::SessionInput,
    legacy_ssh_rsa: bool,
) -> crate::error::Result<Vec<String>> {
    ssh_arguments_with_options(s, legacy_ssh_rsa, false)
}
pub fn ssh_arguments_with_options(
    s: &crate::models::SessionInput,
    legacy_ssh_rsa: bool,
    legacy_transport: bool,
) -> crate::error::Result<Vec<String>> {
    s.validate()?;
    let mut args = vec![
        "-tt".into(),
        "-o".into(),
        "StrictHostKeyChecking=ask".into(),
        "-o".into(),
        "ServerAliveInterval=30".into(),
        "-o".into(),
        "ServerAliveCountMax=3".into(),
        "-o".into(),
        "ConnectTimeout=15".into(),
        "-p".into(),
        s.port.to_string(),
    ];
    if legacy_ssh_rsa {
        args.extend(["-o".into(), "HostKeyAlgorithms=+ssh-rsa".into()]);
    }
    if legacy_transport {
        args.extend(["-o".into(), "KexAlgorithms=+diffie-hellman-group14-sha1,diffie-hellman-group-exchange-sha1,diffie-hellman-group1-sha1".into(), "-o".into(), "Ciphers=+aes256-cbc,aes128-cbc".into(), "-o".into(), "MACs=+hmac-sha1".into()]);
    }
    if !s.username.is_empty() {
        args.extend(["-l".into(), s.username.clone()]);
    }
    args.extend([
        "--".into(),
        s.hostname
            .trim_start_matches('[')
            .trim_end_matches(']')
            .into(),
    ]);
    Ok(args)
}

#[derive(Clone, Copy)]
pub enum ProgramKind {
    Spice,
    Ssh,
    Rdp,
    Vnc,
    Terminal,
}
impl ProgramKind {
    pub fn defaults(self) -> &'static [&'static str] {
        match self {
            Self::Spice => &["remote-viewer"],
            Self::Ssh => &["ssh"],
            Self::Vnc => &["vncviewer", "tigervncviewer", "xtigervncviewer"],
            Self::Rdp => {
                if cfg!(windows) {
                    &["mstsc"]
                } else {
                    &["xfreerdp3", "xfreerdp"]
                }
            }
            Self::Terminal => {
                if cfg!(windows) {
                    &["pwsh", "powershell"]
                } else {
                    &["bash", "sh"]
                }
            }
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Spice => "SPICE (bibliothèque native)",
            Self::Ssh => "OpenSSH",
            Self::Rdp => "Client RDP",
            Self::Vnc => "Client VNC (TigerVNC)",
            Self::Terminal => "Terminal local",
        }
    }
}
pub fn resolve_program(configured: &str, kind: ProgramKind) -> crate::error::Result<PathBuf> {
    use crate::error::AppError;
    if matches!(kind, ProgramKind::Spice) {
        return embedded_spice::runtime_path(configured);
    }
    if configured.is_empty() {
        return find_program(kind.defaults()).ok_or_else(|| AppError::Operation(format!(
            "{} introuvable dans PATH. Ouvrez Paramètres > Applications externes et sélectionnez son exécutable. Consultez Aide > Configurer les connexions.", kind.label())));
    }
    let path = PathBuf::from(configured);
    let invalid = || {
        AppError::Validation(format!(
            "{} : sélectionnez un fichier exécutable existant avec un chemin absolu, sans guillemets ni arguments.",
            kind.label()
        ))
    };
    if configured.chars().any(char::is_control) || !path.is_absolute() || !path.is_file() {
        return Err(invalid());
    }
    #[cfg(windows)]
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
    {
        return Err(invalid());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if std::fs::metadata(&path)
            .map_err(|_| invalid())?
            .permissions()
            .mode()
            & 0o111
            == 0
        {
            return Err(invalid());
        }
    }
    Ok(path)
}
impl crate::models::ExternalPrograms {
    pub fn validate(&self) -> crate::error::Result<()> {
        for (value, kind) in [
            (&self.spice, ProgramKind::Spice),
            (&self.ssh, ProgramKind::Ssh),
            (&self.rdp, ProgramKind::Rdp),
            (&self.vnc, ProgramKind::Vnc),
            (&self.terminal, ProgramKind::Terminal),
        ] {
            if !value.is_empty() {
                resolve_program(value, kind)?;
            }
        }
        Ok(())
    }
}

pub(crate) mod proxmox_terminal;
