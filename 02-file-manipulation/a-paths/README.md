# Cours : `std::path` : manipuler les chemins

1. **Pourquoi pas de simples `String` ?**

Un chemin de fichier n'est pas un texte comme un autre :

- le séparateur est `/` sur Linux et macOS, `\` sur Windows ;
- un chemin peut désigner un fichier **ou un dossier** ;
- certaines opérations (extension, nom du fichier) sont des questions de **structure**, pas de texte.

La bibliothèque standard fournit donc deux types dédiés, dans le module `std::path` :

```rust
use std::path::Path;
```

2. **`Path` et `PathBuf` : la même distinction que `&str` / `String`**

|          | `&Path`                   | `PathBuf`                                |
| :------- | :------------------------ | :--------------------------------------- |
| Rôle     | une **vue** sur un chemin | un chemin **possédé**, modifiable        |
| Analogie | `&str`                    | `String`                                 |
| Création | `Path::new("...")`        | `PathBuf::new()`, `PathBuf::from("...")` |

```rust
use std::path::{Path, PathBuf};

fn main() {
    let simple = Path::new("notes.txt");   // &Path
    let mut complet = PathBuf::from("data"); // PathBuf, modifiable
    complet.push("notes.txt");              // ajoute un segment
}
```

3. **Construire des chemins avec `join`**

N'écris **jamais** de chemins à la main en concaténant des chaînes : `format!("{}/{}", dossier, fichier)` casse sur Windows. Utilise `join` :

```rust
use std::path::Path;

fn main() {
    let chemin = Path::new("dossier").join("sous-dossier").join("notes.txt");

    println!("{}", chemin.display()); // dossier/sous-dossier/notes.txt
}
```

`join` accepte n'importe quel segment : s'il est absolu, il remplace tout le chemin (`Path::new("a").join("/b")` → `/b`).

> **Afficher un chemin** : `println!("{}", chemin)` ne compile pas, `Path` n'implémente pas `Display`. La méthode dédiée est `chemin.display()`.

4. **Décomposer un chemin**

```rust
use std::path::Path;

fn main() {
    let chemin = Path::new("docs/rapport.final.pdf");

    println!("{:?}", chemin.file_name());    // Some("rapport.final.pdf")
    println!("{:?}", chemin.file_stem());    // Some("rapport.final")
    println!("{:?}", chemin.extension());    // Some("pdf")
    println!("{:?}", chemin.parent());       // Some("docs")
}
```

**Attention** : ces méthodes renvoient un `Option` — il n'y a pas toujours de réponse (un chemin se terminant par `/` n'a pas de « fichier »). C'est pourquoi on les affiche avec `{:?}`. Le type `Option` est détaillé dans le chapitre 03-error-handling : pour l'instant, retiens que `Some(...)` veut dire « voilà » et `None` « rien ».

5. **Vérifier ce qu'un chemin désigne**

```rust
use std::path::Path;

fn main() {
    let p = Path::new("src");

    println!("{}", p.exists());  // true
    println!("{}", p.is_dir());  // true
    println!("{}", p.is_file()); // false
}
```

Ces trois-là sont **simples** : elles renvoient un `bool`, pas un `Option`.

6. **Chemins relatifs et absolus**

- **Absolu** : il part de la racine (`/home/moi/notes.txt`, `C:\Users\moi\notes.txt`).
- **Relatif** : il part du **dossier courant** du processus (`notes.txt`, `src/main.rs`).

Règle essentielle quand tu lanceras ton propre programme : les chemins relatifs sont résolus depuis le dossier **depuis lequel tu lances la commande**, pas depuis l'emplacement de l'exécutable compilé dans `target/`. Si tu lances `cargo run` depuis la racine de ton crate, alors `"notes.txt"` désigne bien le fichier à la racine de ce crate.

**À retenir**

- `&Path` (vue) / `PathBuf` (possédé) : le couple `&str` / `String` des chemins.
- Construis les chemins avec `join`, jamais en concaténant des chaînes.
- Affiche avec `chemin.display()` — `{:?}` si tu veux voir les `Option` retournés par `file_name` et `extension`.
- `exists()`, `is_dir()`, `is_file()` renvoient un `bool`.
- Un chemin relatif est résolu depuis le **dossier courant** du processus.

**À consulter**

- Doc standard : [`std::path::Path`](https://doc.rust-lang.org/std/path/struct.Path.html) (méthodes `join`, `file_name`, `extension`, `parent`).
- The **Rust Programming Language**, chapitre 12.2 : **Reading a File** (premier contact concret avec les chemins dans un vrai programme).

Lis ces ressources **après** avoir tenté l'exercice, pas avant.

# Exercice

Crée un crate avec `cargo new chemins` et travaille dans `src/main.rs`.

## Partie 1 : construire un chemin

1. Construis avec `join` le chemin `data/notes.txt` dans une variable, puis affiche-le avec `display()`.
2. Ajoute un troisième segment `"archive"` **avant** `notes.txt` (réécris la chaîne de `join`) et affiche le résultat.
3. Essaie d'afficher le chemin **sans** `.display()` : lis l'erreur, puis corrige.

## Partie 2 : décomposer

Avec le chemin `docs/rapport.final.pdf`, affiche `file_name()`, `file_stem()`, `extension()` et `parent()` avec `{:?}`. Puis affiche le **même** chemin construit avec `Path::new("docs")` (sans fichier) et observe la différence sur `file_name()`.

## Partie 3 : vérifier

Écris un programme qui teste et affiche le résultat de `exists()`, `is_dir()` et `is_file()` pour :

1. `"src"` (un dossier)
2. `"Cargo.toml"` (un fichier)
3. `"ce_fichier_n_existe_pas.txt"`

Compare avec la réalité : `ls` (Linux/macOS) ou `dir` (Windows).

## Partie 4 : le dossier courant

1. Dans le terminal, `cd` dans le dossier de ton crate et lance `cargo run` : vérifie que `"src"` existe bien.
2. Maintenant lance le **même** binaire depuis un autre dossier (par ex. `target/debug/chemins` en tapant `./target/debug/chemins` depuis le dossier parent) : observe que `"src"` n'existe plus. C'est la preuve qu'un chemin relatif dépend du dossier courant — exactement ce que tu viens de lire dans le cours.
3. Écris la phrase « un chemin relatif est résolu depuis … » avec tes propres mots.

## Partie 5 : `PathBuf` modifiable

Crée un `PathBuf` vide, pousse-y `"dossier"` puis `"fichier.txt"` avec `push`, et affiche le chemin final. Puis affiche `extension()` avec `{:?}`.

**Pour valider**, réponds dans tes propres mots :

- Pourquoi préfère-t-on `join` à `format!` pour construire un chemin ?
- Pourquoi `file_name()` affiche-t-il `Some(...)` et pas directement le nom du fichier ?
- D'où part un chemin relatif quand ton programme s'exécute ?
