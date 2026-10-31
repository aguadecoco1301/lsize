use colored::Colorize;
use humansize::{BINARY, format_size};
use std::fs;
use std::path::Path;

fn main() {
    let dir: String = match std::env::args().nth(1) {
        Some(dir) => dir,
        None => String::from("."),
    };

    println!("{}", std::fs::canonicalize(&dir).expect("error").display());
    let mut parent = match ls_parent(&dir) {
        Ok(parent) => parent,
        Err(e) => {
            println!("error: {e}: {dir}");
            return;
        }
    };
    // Ordenar
    parent.sort_by(|a, b| {
        b.2.cmp(&a.2) // .2 = is_dir | false < true. Va primero los directorios (true)
            .then_with(|| b.1.cmp(&a.1)) // .1 = size | mayor a menor	
    });
    print_results(parent);
}

fn ls_parent(dir: &String) -> std::io::Result<Vec<(String, u64, bool)>> {
    // filename | size (B) | is_dir
    let mut resultados: Vec<(String, u64, bool)> = Vec::new();
    let d = fs::read_dir(dir)?;

    for f in d {
        let file = f?;
        if file.file_type()?.is_dir() {
            resultados.push((
                file.file_name().to_string_lossy().into_owned(),
                size_child(&file.path())?,
                true,
            ));
        } else {
            resultados.push((
                file.file_name().to_string_lossy().into_owned(),
                file.metadata()?.len(),
                false,
            ));
        }
    }
    Ok(resultados)
}

fn size_child(path: &Path) -> std::io::Result<u64> {
    let mut salida: u64 = 0;
    let d = match fs::read_dir(path) {
        Ok(d) => d,
        Err(e) => {
            println!("warning: {e}: {}", path.display());
            return Ok(0);
        }
    };
    for f in d {
        let file = f?;
        if file.file_type()?.is_dir() {
            salida += size_child(&file.path())?;
        } else {
            salida += file.metadata()?.len();
        }
    }
    Ok(salida)
}

fn print_results(results: Vec<(String, u64, bool)>) {
    let total: u64 = results.iter().map(|file| file.1).sum();
    println!("{:<18}{:>12}\n", "TOTAL", format_size(total, BINARY));
    println!("{:<18}{:>12}", "NAME", "SIZE");
    for file in &results {
        if file.2 {
            // file.2 = is_dir
            println!(
                "{:<18}{:>12}",
                correct_len(&file.0, file.2).bold().blue(),
                format_size(file.1, BINARY)
            );
        } else {
            println!(
                "{:<18}{:>12}",
                correct_len(&file.0, file.2),
                format_size(file.1, BINARY)
            );
        }
    }
}

fn correct_len(nombre: &str, is_dir: bool) -> String {
    let take = if is_dir { 13 } else { 14 };
    let suffix = if is_dir { "/" } else { "" };

    if nombre.chars().count() > 18 {
        format!(
            "{}{}{suffix}",
            nombre.chars().take(take).collect::<String>(),
            "..."
        )
    } else {
        format!("{}{suffix}", nombre)
    }
}
