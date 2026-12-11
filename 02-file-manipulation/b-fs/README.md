# Cours : `std::fs` : accéder aux fichiers

1. **Le module `std::fs`**

`std::fs` regroupe les opérations **de haut niveau** sur le système de fichiers : lire, écrire, copier, supprimer, lister. Pour l'instant tu n'as besoin que de savoir qu'elles existent et d'une méthode pour les appeler sans paniquer.

**Une notion à garder en tête (détail au chapitre 03)**

Ouvrir ou lire un fichier **peut échouer** : le fichier n'existe pas, le chemin est faux, tu n'as pas les permissions. Les fonctions de `fs` signalent donc ce risque avec un type `Result` (« succès ou erreur »). En attendant de le maîtriser, on utilise `.expect("message")` : elle renvoie la valeur si tout va bien, sinon **arrête le programme en affichant ton message**. Tu comprendras précisément pourquoi, et comment faire mieux, dans le chapitre 03-error-handling.

```rust
use std::fs;

fn main() {
    let contenu = fs::read_to_string("notes.txt")
        .expect("impossible de lire notes.txt");
    println!("{}", contenu);
}
```

2. **Lire : `read_to_string`**

```rust
use std::fs;

let contenu: String = fs::read_to_string("chemin/vers/fichier.txt")?;
```

- retourne le fichier **entier** sous forme de `String` ;
- pratique pour les fichiers modestes (configuration, texte, notes) ;
- pour de très gros fichiers, on préférera lire par morceaux (leçons `File` et `BufReader`).

3. **Écrire : `write`**

```rust
use std::fs;

fs::write("notes.txt", "ligne 1\nligne 2\n").expect("écriture impossible");
```

⚠️ `write` **écrase tout le fichier** s'il existe déjà. Il n'y a pas de « mode ajout » ici (on le verra avec `OpenOptions` dans la leçon `File`).

4. **Copier, déplacer, supprimer, créer un dossier**

```rust
use std::fs;

fs::copy("a.txt", "b.txt").expect("copie impossible");  // renvoie la taille copiée
fs::rename("b.txt", "c.txt").expect("renommage");       // déplacer / renommer
fs::remove_file("c.txt").expect("suppression");         // supprimer un fichier
fs::create_dir_all("sortie/sous").expect("création");   // créer un dossier (et ses parents)
```

5. **Métadonnées : `metadata`**

```rust
use std::fs;

let infos = fs::metadata("notes.txt").expect("fichier introuvable");

println!("{} octets", infos.len());
println!("dossier ? {}", infos.is_dir());
println!("fichier ? {}", infos.is_file());
```

`metadata` renvoie aussi un `Result` : le fichier peut ne pas exister.

6. **Lister un dossier : `read_dir`**

```rust
use std::fs;

for entree in fs::read_dir(".").expect("dossier illisible") {
    let entree = entree.expect("entrée illisible");
    println!("{}", entree.file_name().to_string_lossy());
}
```

Chaque entrée est une `DirEntry` : `file_name()` renvoie le nom du fichier (sans le dossier), `path()` le chemin complet.

7. **Quand utiliser quoi ?**

| Besoin                                | Outil                                   |
| ------------------------------------- | --------------------------------------- |
| Lire un fichier entier en une ligne   | `fs::read_to_string`                    |
| Écrire (ou écraser) un fichier entier | `fs::write`                             |
| Lire par morceaux ou ligne par ligne  | `File` + `BufReader` (leçons suivantes) |
| Écrire **en ajout**, sans écraser     | `OpenOptions` (leçon `File`)            |

**À retenir**

- `fs::read_to_string` lit tout, `fs::write` écrit tout **en écrasant**.
- `copy`, `rename`, `remove_file`, `create_dir_all` : les opérations classiques du système de fichiers.
- `metadata` donne la taille et le type (fichier/dossier).
- `read_dir` itère sur le contenu d'un dossier.
- Tout cela peut échouer : d'où `expect(...)` pour l'instant, et le chapitre 03 pour bien faire.

**À consulter**

- Doc standard : [`std::fs`](https://doc.rust-lang.org/std/fs/index.html) (fonctions `read_to_string`, `write`, `copy`, `read_dir`).
- The **Rust Programming Language**, chapitre 12.2 : **Reading a File**.

Lis ces ressources **après** avoir tenté l'exercice, pas avant.

# Exercice

Crée un crate avec `cargo new fichiers` : toutes les opérations se feront depuis la racine de ce crate (rappelle-toi du dossier courant vu dans la leçon précédente).

## Partie 1 : écrire puis lire

1. Écris `"première ligne\nseconde ligne\n"` dans `notes.txt` avec `fs::write`.
2. Relis ce même fichier avec `fs::read_to_string` et affiche son contenu.
3. Relance le programme : le fichier existe déjà, `write` l'a écrasé. Vérifie avec `cat notes.txt` (ou `type` sur Windows) ce qui reste dedans.

## Partie 2 : métadonnées

1. Avec `fs::metadata`, affiche la taille en octets de `notes.txt` — vérifie-la avec `ls -l` (ou `dir`).
2. Affiche `is_dir()` pour `"src"` et pour `notes.txt`.
3. Essaie `fs::metadata("inexistant.txt").expect("...")` : observe le panic et son message.

## Partie 3 : copier et nettoyer

1. Copie `notes.txt` vers `copie.txt` avec `fs::copy` et affiche le nombre d'octets copiés (valeur de retour).
2. Renomme `copie.txt` en `archive.txt` avec `fs::rename`.
3. Supprime `archive.txt` avec `fs::remove_file`.
4. Vérifie avec `exists()` que les trois fichiers sont bien dans l'état attendu.

## Partie 4 : un dossier et son contenu

1. Crée le dossier `sortie` avec `create_dir_all`.
2. Écris `sortie/resultat.txt` (le chemin se construit avec… `join` !).
3. Liste le contenu de `sortie` avec `read_dir` et affiche le nom de chaque entrée.
4. Liste le dossier `"."` et cherche `notes.txt` dans la sortie.

**Pour valider**, réponds dans tes propres mots :

- Que fait `fs::write` sur un fichier qui existe déjà ? Comment ferais-tu pour ajouter une ligne sans tout écraser ?
- Pourquoi `fs::metadata` a-t-elle besoin d'un `expect` alors que `Path::is_dir()` n'en a pas ?
- À quel moment vaudra-t-il mieux abandonner `read_to_string` au profit d'une lecture par morceaux ?
