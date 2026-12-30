use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

const DEFAULT_MAX_ENTRIES: usize = 50;

/// Devuelve la ruta por defecto del historial dentro de la carpeta de perfil del usuario:
/// `<HOME o USERPROFILE>/.gsima/history`.
pub fn default_history_path() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .filter(|dir| !dir.is_empty())
        .map(|home| PathBuf::from(home).join(".gsima").join("history"))
}

/// Historial persistente de fórmulas `f(x, y, z) = 0` graficadas exitosamente,
/// ordenado de la más reciente a la más antigua.
#[derive(Debug)]
pub struct FunctionHistory {
    path: Option<PathBuf>,
    entries: Vec<String>,
    max_entries: usize,
}

impl FunctionHistory {
    /// Carga el historial desde `<profile>/.gsima/history`.
    pub fn load_default() -> Self {
        Self::load_from_path(default_history_path(), DEFAULT_MAX_ENTRIES)
    }

    /// Carga el historial desde una ruta específica (creará sus carpetas al guardar).
    pub fn load_from_path(path: Option<PathBuf>, max_entries: usize) -> Self {
        let mut entries = Vec::new();
        if let Some(ref p) = path {
            if let Ok(content) = fs::read_to_string(p) {
                let mut seen = HashSet::new();
                for raw in content.lines() {
                    let trimmed = raw.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    if seen.insert(trimmed.to_owned()) {
                        entries.push(trimmed.to_owned());
                    }
                    if entries.len() >= max_entries {
                        break;
                    }
                }
            }
        }

        Self {
            path,
            entries,
            max_entries: max_entries.max(1),
        }
    }

    pub fn entries(&self) -> &[String] {
        &self.entries
    }

    /// Registra una fórmula graficada con éxito, moviéndola al inicio si ya existía,
    /// y la persiste en disco. Devuelve `Some(err)` solo si falla la escritura en disco.
    pub fn record(&mut self, expression: &str) -> Result<(), std::io::Error> {
        let cleaned = expression.trim();
        if cleaned.is_empty() {
            return Ok(());
        }

        self.entries.retain(|item| item != cleaned);
        self.entries.insert(0, cleaned.to_owned());
        self.entries.truncate(self.max_entries);
        self.save()
    }

    fn save(&self) -> Result<(), std::io::Error> {
        let Some(ref path) = self.path else {
            return Ok(());
        };
        save_lines(path, &self.entries)
    }
}

fn save_lines(path: &Path, entries: &[String]) -> Result<(), std::io::Error> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut content = entries.join("\n");
    if !content.is_empty() {
        content.push('\n');
    }
    fs::write(path, content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_history_path(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir()
            .join(format!("gsima_test_{name}_{}_{nanos}", std::process::id()))
            .join(".gsima")
            .join("history")
    }

    #[test]
    fn loads_empty_when_history_file_does_not_exist() {
        let path = unique_temp_history_path("missing");
        let history = FunctionHistory::load_from_path(Some(path), 10);
        assert!(history.entries().is_empty());
    }

    #[test]
    fn records_deduplicates_and_persists_in_mru_order() {
        let path = unique_temp_history_path("persist");
        let root_tmp = path.parent().unwrap().parent().unwrap().to_path_buf();

        let mut history = FunctionHistory::load_from_path(Some(path.clone()), 3);
        history.record("x^2 + y^2 + z^2 - 1").unwrap();
        history.record("  sin(x) + cos(y) - z  ").unwrap();
        history.record("x^2 + y^2 - z^2 - 0.25").unwrap();
        // Re-registrar la primera debe moverla al frente sin duplicar
        history.record("x^2 + y^2 + z^2 - 1").unwrap();
        // Ignorar entradas vacías
        history.record("   ").unwrap();

        assert_eq!(
            history.entries(),
            &[
                "x^2 + y^2 + z^2 - 1",
                "x^2 + y^2 - z^2 - 0.25",
                "sin(x) + cos(y) - z",
            ]
        );

        // Recargar desde disco verifica persistencia real en .gsima/history
        let reloaded = FunctionHistory::load_from_path(Some(path), 3);
        assert_eq!(reloaded.entries(), history.entries());

        // Limitar capacidad máxima al agregar una cuarta fórmula distinta
        let mut capped = reloaded;
        capped.record("x + y + z").unwrap();
        assert_eq!(
            capped.entries(),
            &[
                "x + y + z",
                "x^2 + y^2 + z^2 - 1",
                "x^2 + y^2 - z^2 - 0.25",
            ]
        );

        let _ = fs::remove_dir_all(root_tmp);
    }
}
