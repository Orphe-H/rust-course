# Cours : `std::path` : manipuler les chemins

## 1. Pourquoi pas de simples `String` ?

Un chemin de fichier n'est pas un texte comme un autre :

- le séparateur est `/` sur Linux et macOS, `\` sur Windows (qui accepte aussi souvent `/`) ;
- un chemin peut désigner un fichier **ou un dossier** ;
- certaines opérations (extension, nom du fichier) sont des questions de **structure**, pas de texte.

La bibliothèque standard fournit donc deux types dédiés, dans le module `std::path` :

```rust
use std::path::{Path, PathBuf};
```

## 2. `Path` et `PathBuf` : la même distinction que `&str` / `String`

|          | `&Path`                   | `PathBuf`                                |
| :------- | :------------------------ | :--------------------------------------- |
| Rôle     | une **vue** sur un chemin | un chemin **possédé**, modifiable        |
| Analogie | `&str`                    | `String`                                 |
| Création | `Path::new("...")`        | `PathBuf::new()`, `PathBuf::from("...")` |

```rust
use std::path::{Path, PathBuf};

fn main() {
    let simple = Path::new("notes.txt");     // &Path
    let mut complet = PathBuf::from("data"); // PathBuf, modifiable
    complet.push("notes.txt");               // ajoute un segment
}
```

## 3. Construire des chemins avec `join`

Évite de construire des chemins en concaténant des chaînes. `format!("{}/{}", dossier, fichier)` impose le séparateur `/`, peut produire un double séparateur (`data//notes.txt`) et, si `dossier` est vide, donne un chemin partant de la racine (`/notes.txt`). Utilise `join` :

```rust
use std::path::Path;

fn main() {
    let chemin = Path::new("dossier").join("sous-dossier").join("notes.txt");

    println!("{}", chemin.display());
    // Linux/macOS : dossier/sous-dossier/notes.txt
    // Windows     : dossier\sous-dossier\notes.txt
}
```

**Attention** : si le segment passé à `join` est absolu, il remplace tout le chemin (`Path::new("a").join("/b")` → `/b`).

> **Afficher un chemin** : `println!("{}", chemin)` ne compile pas, car `Path` n'implémente pas `Display`. La méthode dédiée est `chemin.display()`.

## 4. Décomposer un chemin

```rust
use std::path::Path;

fn main() {
    let chemin = Path::new("docs/rapport.final.pdf");

    println!("{:?}", chemin.file_name()); // Some("rapport.final.pdf")
    println!("{:?}", chemin.file_stem()); // Some("rapport.final")
    println!("{:?}", chemin.extension()); // Some("pdf")
    println!("{:?}", chemin.parent());    // Some("docs")
}
```

**Attention** : ces méthodes renvoient un `Option`, car il n'y a pas toujours de réponse. Par exemple, `/` et `docs/..` n'ont pas de nom de fichier : `file_name()` renvoie `None`. C'est pourquoi on les affiche avec `{:?}`. Le type `Option` est détaillé dans le chapitre 03-error-handling : pour l'instant, retiens que `Some(...)` veut dire « voilà » et `None` « rien ».

Ces méthodes analysent uniquement le **texte** du chemin, sans consulter le disque :

- `Path::new("docs").file_name()` renvoie `Some("docs")`, qu'il s'agisse d'un fichier ou d'un dossier ;
- un `/` final est ignoré : `Path::new("docs/").file_name()` renvoie aussi `Some("docs")`.

## 5. Vérifier ce qu'un chemin désigne

```rust
use std::path::Path;

fn main() {
    let p = Path::new("src");

    // Résultats obtenus depuis la racine d'un crate
    println!("{}", p.exists());  // true
    println!("{}", p.is_dir());  // true
    println!("{}", p.is_file()); // false
}
```

Contrairement aux précédentes, ces trois méthodes consultent le disque. Elles renvoient un `bool`, pas un `Option`. Elles renvoient aussi `false` quand la vérification est impossible (droits insuffisants, par exemple).

## 6. Chemins relatifs et absolus

- **Absolu** : il part de la racine (`/home/moi/notes.txt`, `C:\Users\moi\notes.txt`).
- **Relatif** : il part du **dossier courant** du processus (`notes.txt`, `src/main.rs`).

Règle essentielle quand tu lanceras ton propre programme : les chemins relatifs sont résolus depuis le dossier courant, en général celui **depuis lequel tu lances la commande**, et non depuis l'emplacement de l'exécutable compilé dans `target/`. Si tu lances `cargo run` depuis la racine de ton crate, alors `"notes.txt"` désigne bien le fichier à la racine de ce crate.

## À retenir

- `&Path` (vue) / `PathBuf` (possédé) : le couple `&str` / `String` des chemins.
- Construis les chemins avec `join`, pas en concaténant des chaînes.
- Affiche un chemin avec `chemin.display()`, et les `Option` renvoyés par `file_name` et `extension` avec `{:?}`.
- `exists()`, `is_dir()`, `is_file()` consultent le disque et renvoient un `bool`.
- Un chemin relatif est résolu depuis le **dossier courant** du processus.

## À consulter

- Doc standard : [`std::path::Path`](https://doc.rust-lang.org/std/path/struct.Path.html) (méthodes `join`, `file_name`, `extension`, `parent`).
- The **Rust Programming Language**, chapitre 12.2 : **Reading a File** (premier contact concret avec les chemins dans un vrai programme).

Lis ces ressources **après** avoir tenté l'exercice, pas avant.

---

# Exercice

Crée un crate avec `cargo new chemins` et travaille dans `src/main.rs`.

## Partie 1 : construire un chemin

1. Construis avec `join` le chemin `data/notes.txt` dans une variable, puis affiche-le avec `display()`.
2. Ajoute un troisième segment `"archive"` **avant** `notes.txt` (réécris la chaîne de `join`) et affiche le résultat.
3. Essaie d'afficher le chemin **sans** `.display()` : lis l'erreur, puis corrige.

## Partie 2 : décomposer

1. Avec le chemin `docs/rapport.final.pdf`, affiche `file_name()`, `file_stem()`, `extension()` et `parent()` avec `{:?}`.
2. Affiche les mêmes informations pour `Path::new("docs")` et observe les différences.
3. Affiche `file_name()` pour `Path::new("docs/")` puis `Path::new("docs/..")`. Lequel renvoie `None` ?

## Partie 3 : vérifier

Écris un programme qui teste et affiche le résultat de `exists()`, `is_dir()` et `is_file()` pour :

1. `"src"` (un dossier)
2. `"Cargo.toml"` (un fichier)
3. `"ce_fichier_n_existe_pas.txt"`

Affiche le nom du chemin à côté de chaque résultat, puis compare avec la réalité : `ls` (Linux/macOS) ou `dir` (Windows).

## Partie 4 : le dossier courant

1. Dans le terminal, `cd` dans le dossier de ton crate et lance `cargo run` : vérifie que `"src"` existe bien.
2. Remonte dans le dossier parent (`cd ..`) et lance le **même** binaire avec `./chemins/target/debug/chemins` (Windows : `.\chemins\target\debug\chemins.exe`). Observe que `"src"` n'est plus trouvé, à moins que le dossier parent contienne lui aussi un `src`.
3. Écris la phrase « un chemin relatif est résolu depuis … » avec tes propres mots.

## Partie 5 : `PathBuf` modifiable

Crée un `PathBuf` vide, pousse-y `"dossier"` puis `"fichier.txt"` avec `push`, et affiche le chemin final. Puis affiche `extension()` avec `{:?}`.

## Pour valider

Réponds avec tes propres mots :

- Pourquoi préfère-t-on `join` à `format!` pour construire un chemin ?
- Pourquoi `file_name()` renvoie-t-il un `Option` et pas directement le nom ?
- D'où part un chemin relatif quand ton programme s'exécute ?
