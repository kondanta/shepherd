use color_eyre::Result;
use eyre::{WrapErr, eyre};
use std::{future::Future, path::Path, process::Stdio, time::Duration};
use tokio::{process::Command as TokioCommand, time::timeout};

// Per-operation ceiling: kills the docker child on expiry via kill_on_drop(true).
const DOCKER_COMMAND_TIMEOUT: Duration = Duration::from_secs(600);

/// Run by the `shepherd-updater` container as `sh -c SCRIPT shepherd-updater
/// <compose file> <service> <image>`.
///
/// The updater reads the compose file from disk after Shepherd validated
/// `<image>`, so the file can have changed in between (for example a poll
/// writing a `latest` tag that the tag policy rejects). Apply the file only if
/// the service itself still uses the validated image; otherwise abort and leave
/// the current container running. Asking for `config --images <service>`
/// (not the whole file) keeps another service with the same image from
/// satisfying the check, and still resolves a service that has `profiles`.
const SELF_UPDATER_SCRIPT: &str = r#"
docker compose -f "$1" config --images "$2" | grep -qxF -- "$3" || {
    echo "shepherd-updater: $2 no longer uses $3 in $1, not updating" >&2
    exit 1
}
exec docker compose -f "$1" up -d --force-recreate --no-deps "$2"
"#;

/// Provides an interface for Docker container lifecycle operations.
///
/// Implementations allow pulling images and managing Docker Compose services,
/// enabling unit testing via mocks or fake implementations.
pub trait DockerExecutor: Clone + Send + Sync + 'static {
    /// Pulls a target container image from a registry
    fn pull_image(&self, image: &str) -> impl Future<Output = Result<()>> + Send;

    /// Forces a restart and recreation of a specific Compose service
    fn restart_compose_service(
        &self,
        compose_file: &Path,
        service_name: &str,
    ) -> impl Future<Output = Result<()>> + Send;

    /// Starts or updates a single service defined in a Compose file without recreating dependencies
    fn compose_up_service(
        &self,
        compose_file: &Path,
        service_name: &str,
    ) -> impl Future<Output = Result<()>> + Send;

    fn check_available(&self) -> impl Future<Output = bool> + Send;

    fn spawn_self_updater(
        &self,
        compose_file: &Path,
        service_name: &str,
        root_dir: &str,
        image: &str,
    ) -> impl Future<Output = Result<()>> + Send;

    fn cleanup_updater_container(&self) -> impl Future<Output = Result<()>> + Send;

    /// Image the running container for this compose service was created with,
    /// or `None` if no such container exists.
    fn running_image(
        &self,
        compose_file: &Path,
        service_name: &str,
    ) -> impl Future<Output = Result<Option<String>>> + Send;
}

#[derive(Clone)]
pub struct DockerClient {
    /// System path to the local `docker` executable
    docker_bin: String,
}

impl DockerClient {
    /// Creates a new DockerClient
    ///
    /// Returns an error if the docker binary cannot be located on 'PATH'
    /// or if docker compose (v2) is unavailable.
    pub async fn new() -> Result<Self> {
        let docker_bin = Self::find_executable("docker")?;
        Self::verify_compose_available(&docker_bin).await?;
        Ok(Self { docker_bin })
    }

    /// Resolves the absolute system path for a given binary name using the environment 'PATH'
    fn find_executable(name: &str) -> Result<String> {
        which::which(name)
            .wrap_err_with(|| format!("Failed to find executable: {}", name))
            .map(|p| p.to_string_lossy().to_string())
    }

    /// Verifies that the docker compose V2 is installed
    /// V2 means `docker compose`.
    pub(crate) async fn verify_compose_available(docker_bin: &str) -> Result<()> {
        let ok = TokioCommand::new(docker_bin)
            .args(["compose", "version"])
            .output()
            .await
            .map(|o| o.status.success())
            .unwrap_or(false);

        if ok { Ok(()) } else { Err(eyre!("Failed to find docker compose plugin")) }
    }

    #[tracing::instrument(skip(self), fields(image = %image))]
    pub async fn pull_image(&self, image: &str) -> Result<()> {
        let child = TokioCommand::new(&self.docker_bin)
            .args(["pull", image])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .wrap_err("Failed to spawn docker pull")?;

        let output = timeout(DOCKER_COMMAND_TIMEOUT, child.wait_with_output())
            .await
            .map_err(|_| {
                eyre!(
                    "docker pull timed out after {}s",
                    DOCKER_COMMAND_TIMEOUT.as_secs()
                )
            })?
            .wrap_err("Failed to execute docker pull command")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(eyre!("Docker pull failed: {}", stderr));
        }

        Ok(())
    }

    #[tracing::instrument(skip(self), fields(service = %service_name, file = ?compose_file))]
    pub async fn restart_compose_service(
        &self,
        compose_file: &Path,
        service_name: &str,
    ) -> Result<()> {
        self.compose_up(compose_file, service_name, true).await
    }

    #[tracing::instrument(skip(self), fields(service = %service_name, file = ?compose_file))]
    pub async fn compose_up_service(
        &self,
        compose_file: &Path,
        service_name: &str,
    ) -> Result<()> {
        self.compose_up(compose_file, service_name, false).await
    }

    async fn compose_up(
        &self,
        compose_file: &Path,
        service_name: &str,
        force_recreate: bool,
    ) -> Result<()> {
        let compose_dir = compose_file.parent().ok_or_else(|| {
            eyre!("Failed to get parent directory of compose file")
        })?;

        let file_name =
            compose_file.file_name().and_then(|n| n.to_str()).ok_or_else(|| {
                eyre!("Compose file path is not valid UTF-8: {compose_file:?}")
            })?;

        let mut up_args = vec!["up", "-d", "--no-deps"];
        if force_recreate {
            up_args.push("--force-recreate");
        }
        up_args.push(service_name);

        let child = TokioCommand::new(&self.docker_bin)
            .current_dir(compose_dir)
            .arg("compose")
            .args(["-f", file_name])
            .args(&up_args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .wrap_err("Failed to spawn docker compose up")?;

        let output = timeout(DOCKER_COMMAND_TIMEOUT, child.wait_with_output())
            .await
            .map_err(|_| {
                eyre!(
                    "docker compose up timed out after {}s",
                    DOCKER_COMMAND_TIMEOUT.as_secs()
                )
            })?
            .wrap_err("Failed to execute docker compose up command")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(eyre!("docker compose up failed: {}", stderr));
        }

        Ok(())
    }

    async fn run_self_updater(
        &self,
        compose_file: &Path,
        service_name: &str,
        root_dir: &str,
        image: &str,
    ) -> Result<()> {
        let compose_path = compose_file.to_string_lossy();
        let root_vol = format!("{root_dir}:{root_dir}");

        let args = vec![
            "--name",
            "shepherd-updater",
            "-v",
            "/var/run/docker.sock:/var/run/docker.sock",
            "-v",
            &root_vol,
            "--entrypoint",
            "sh",
            image,
            "-c",
            SELF_UPDATER_SCRIPT,
            "shepherd-updater",
            &compose_path,
            service_name,
            image,
        ];
        let child = TokioCommand::new(&self.docker_bin)
            .args(["run", "--rm", "-d"])
            .args(&args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .wrap_err("Failed to spawn shepherd-updater container")?;

        let output = timeout(DOCKER_COMMAND_TIMEOUT, child.wait_with_output())
            .await
            .map_err(|_| eyre!("docker run shepherd-updater timed out"))?
            .wrap_err("Failed to execute docker run for shepherd-updater")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(eyre!(
                "Failed to start shepherd-updater container: {stderr}"
            ));
        }

        Ok(())
    }

    async fn query_running_image(
        &self,
        compose_file: &Path,
        service_name: &str,
    ) -> Result<Option<String>> {
        // Same-named services in other projects are told apart by config file
        // below; `docker ps` cannot match one entry of the comma-separated
        // label. One-off `compose run` containers carry the same labels, so
        // only `oneoff=False` (real service containers) are considered.
        let child = TokioCommand::new(&self.docker_bin)
            .args([
                "ps",
                "--format",
                "{{.Image}}\t{{.Label \"com.docker.compose.project.config_files\"}}",
            ])
            .arg("--filter")
            .arg(format!("label=com.docker.compose.service={service_name}"))
            .args(["--filter", "label=com.docker.compose.oneoff=False"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .wrap_err("Failed to spawn docker ps")?;

        let output = timeout(DOCKER_COMMAND_TIMEOUT, child.wait_with_output())
            .await
            .map_err(|_| eyre!("docker ps timed out"))?
            .wrap_err("Failed to execute docker ps")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(eyre!("docker ps failed: {stderr}"));
        }

        Ok(image_for_compose_file(
            &String::from_utf8_lossy(&output.stdout),
            compose_file,
        ))
    }

    async fn remove_updater_container(&self) -> Result<()> {
        let child = TokioCommand::new(&self.docker_bin)
            .args(["rm", "-f", "shepherd-updater"])
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .wrap_err("Failed to spawn docker rm for shepherd-updater")?;

        let output = timeout(DOCKER_COMMAND_TIMEOUT, child.wait_with_output())
            .await
            .map_err(|_| {
                eyre!(
                    "docker rm shepherd-updater timed out after {}s",
                    DOCKER_COMMAND_TIMEOUT.as_secs()
                )
            })?
            .wrap_err("Failed to execute docker rm for shepherd-updater")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            // No container to remove is the expected case on a clean startup.
            if stderr.contains("No such container") {
                return Ok(());
            }
            return Err(eyre!("docker rm shepherd-updater failed: {stderr}"));
        }

        Ok(())
    }
}

/// Picks the image of the first `docker ps` line (`image<TAB>config_files`)
/// whose comma-separated `config_files` label includes `compose_file`.
fn image_for_compose_file(ps_output: &str, compose_file: &Path) -> Option<String> {
    let wanted = compose_file.to_string_lossy();
    ps_output.lines().find_map(|line| {
        let (image, files) = line.split_once('\t')?;
        let image = image.trim();
        (!image.is_empty() && files.split(',').any(|f| f.trim() == wanted))
            .then(|| image.to_owned())
    })
}

impl DockerExecutor for DockerClient {
    async fn pull_image(&self, image: &str) -> Result<()> {
        self.pull_image(image).await
    }

    async fn restart_compose_service(
        &self,
        compose_file: &Path,
        service_name: &str,
    ) -> Result<()> {
        self.restart_compose_service(compose_file, service_name).await
    }

    async fn compose_up_service(
        &self,
        compose_file: &Path,
        service_name: &str,
    ) -> Result<()> {
        self.compose_up_service(compose_file, service_name).await
    }

    async fn check_available(&self) -> bool {
        Self::verify_compose_available(&self.docker_bin).await.is_ok()
    }

    async fn spawn_self_updater(
        &self,
        compose_file: &Path,
        service_name: &str,
        root_dir: &str,
        image: &str,
    ) -> Result<()> {
        self.run_self_updater(compose_file, service_name, root_dir, image).await
    }

    async fn cleanup_updater_container(&self) -> Result<()> {
        self.remove_updater_container().await
    }

    async fn running_image(
        &self,
        compose_file: &Path,
        service_name: &str,
    ) -> Result<Option<String>> {
        self.query_running_image(compose_file, service_name).await
    }
}

#[cfg(test)]
#[allow(dead_code)] // This enum is testing only. I'll keep the variables as is.
#[derive(Debug, Clone)]
pub enum DockerCall {
    PullImage(String),
    RestartService { path: std::path::PathBuf, service: String },
    ComposeUp { path: std::path::PathBuf, service: String },
    SpawnSelfUpdater { service: String },
    CleanupUpdater,
}

#[cfg(test)]
use std::sync::{Arc, Mutex};

#[cfg(test)]
#[derive(Clone, Default)]
pub struct CapturingDockerExecutor {
    pub calls: Arc<Mutex<Vec<DockerCall>>>,
    /// What `running_image` reports; `None` means no running container.
    pub running: Arc<Mutex<Option<String>>>,
    /// Makes `spawn_self_updater` fail (after recording the call).
    pub spawn_fails: Arc<Mutex<bool>>,
}

#[cfg(test)]
impl CapturingDockerExecutor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn calls(&self) -> Vec<DockerCall> {
        self.calls.lock().unwrap().clone()
    }
}

#[cfg(test)]
impl DockerExecutor for CapturingDockerExecutor {
    async fn pull_image(&self, image: &str) -> Result<()> {
        self.calls.lock().unwrap().push(DockerCall::PullImage(image.to_string()));
        Ok(())
    }

    async fn restart_compose_service(
        &self,
        compose_file: &Path,
        service_name: &str,
    ) -> Result<()> {
        self.calls.lock().unwrap().push(DockerCall::RestartService {
            path: compose_file.to_path_buf(),
            service: service_name.to_string(),
        });
        Ok(())
    }

    async fn compose_up_service(
        &self,
        compose_file: &Path,
        service_name: &str,
    ) -> Result<()> {
        self.calls.lock().unwrap().push(DockerCall::ComposeUp {
            path: compose_file.to_path_buf(),
            service: service_name.to_string(),
        });
        Ok(())
    }

    async fn check_available(&self) -> bool {
        true
    }

    async fn spawn_self_updater(
        &self,
        _compose_file: &Path,
        service_name: &str,
        _root_dir: &str,
        _image: &str,
    ) -> Result<()> {
        self.calls.lock().unwrap().push(DockerCall::SpawnSelfUpdater {
            service: service_name.to_string(),
        });
        if *self.spawn_fails.lock().unwrap() {
            return Err(eyre!("spawn failed"));
        }
        Ok(())
    }

    async fn cleanup_updater_container(&self) -> Result<()> {
        self.calls.lock().unwrap().push(DockerCall::CleanupUpdater);
        Ok(())
    }

    async fn running_image(
        &self,
        _compose_file: &Path,
        _service_name: &str,
    ) -> Result<Option<String>> {
        Ok(self.running.lock().unwrap().clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    /// Runs `SELF_UPDATER_SCRIPT` against a fake `docker` whose
    /// `compose config --images shepherd` prints `listed`. A whole-file
    /// `config --images` prints a decoy `shepherd:2.0`, as if another service
    /// shared the image. Returns (exit ok, ran `up`).
    fn run_updater_script(listed: &str, expected: &str) -> (bool, bool) {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::TempDir::new().unwrap();
        let log = tmp.path().join("up.log");
        let docker = tmp.path().join("docker");
        std::fs::write(
            &docker,
            format!(
                "#!/bin/sh\n\
                 case \"$*\" in\n\
                 *\" config --images shepherd\") printf '%s\\n' '{listed}' ;;\n\
                 *\" config --images\"*) echo shepherd:2.0 ;;\n\
                 *\" up \"*) echo up >> '{}' ;;\n\
                 esac\n",
                log.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&docker, std::fs::Permissions::from_mode(0o755))
            .unwrap();

        let status = Command::new("sh")
            .args(["-c", SELF_UPDATER_SCRIPT, "shepherd-updater"])
            .args(["/srv/shepherd/docker-compose.yaml", "shepherd", expected])
            .env("PATH", format!("{}:/usr/bin:/bin", tmp.path().display()))
            .output()
            .unwrap()
            .status;
        (status.success(), log.exists())
    }

    #[test]
    fn updater_script_applies_the_validated_image() {
        let (ok, upped) =
            run_updater_script("shepherd:2.0\nother:1", "shepherd:2.0");
        assert!(ok && upped);
    }

    #[test]
    fn updater_script_aborts_when_the_file_names_another_image() {
        let (ok, upped) = run_updater_script("shepherd:latest", "shepherd:2.0");
        assert!(!ok, "must fail so the mismatch is not silent");
        assert!(!upped, "must not recreate the container");
    }

    #[test]
    fn updater_script_ignores_another_service_with_the_same_image() {
        // The whole-file listing would contain shepherd:2.0 (decoy), but the
        // service itself now uses latest.
        let (ok, upped) = run_updater_script("shepherd:latest", "shepherd:2.0");
        assert!(!ok && !upped);
    }

    #[test]
    fn updater_script_does_not_match_an_image_by_prefix() {
        let (_, upped) = run_updater_script("shepherd:2.0.1", "shepherd:2.0");
        assert!(!upped);
    }

    #[test]
    fn image_for_compose_file_matches_one_entry_of_the_label() {
        let ps = "other:1\t/srv/other/compose.yaml\n\
                  shepherd:2\t/srv/a/compose.yaml,/srv/a/extra.yaml\n";
        let pick = |f| image_for_compose_file(ps, Path::new(f));
        assert_eq!(pick("/srv/a/compose.yaml").as_deref(), Some("shepherd:2"));
        assert_eq!(pick("/srv/a/extra.yaml").as_deref(), Some("shepherd:2"));
        assert_eq!(pick("/srv/other/compose.yaml").as_deref(), Some("other:1"));
        assert_eq!(pick("/srv/a/compose"), None);
        assert_eq!(image_for_compose_file("", Path::new("/x")), None);
    }

    #[tokio::test]
    #[ignore] // Requires docker to pull the image, which may not be available in all test environments
    async fn test_pull_image() {
        let client = DockerClient::new().await.unwrap();
        assert!(client.pull_image("alpine:latest").await.is_ok());

        Command::new("docker")
            .args(["rmi", "alpine:latest"])
            .output()
            .expect("Failed to remove test image");
    }

    // Instead of relying on underlying host to provide container runtime, we use mocked version
    #[tokio::test]
    async fn test_docker_executor_logic_with_fake() {
        let executor = CapturingDockerExecutor::new();
        let compose_path = std::path::Path::new("docker-compose.yaml");

        executor.pull_image("alpine:latest").await.unwrap();
        executor.compose_up_service(compose_path, "web").await.unwrap();
        executor.compose_up_service(compose_path, "db").await.unwrap();

        let calls = executor.calls();
        assert_eq!(calls.len(), 3);
        assert!(matches!(calls[0], DockerCall::PullImage(_)));
    }
}
