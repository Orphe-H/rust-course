# Cours : `std::fs` : accéder aux fichiers

## 1. Le module `std::fs`

`std::fs` regroupe les opérations **de haut niveau** sur le système de fichiers : lire, écrire, copier, supprimer, lister. Pour l'instant tu n'as besoin que de savoir qu'elles existent et d'une méthode pour les appeler sans paniquer.

**Une notion à garder en tête (détail au chapitre 03)**

Ouvrir ou lire un fichier **peut échouer** : le fichier n'existe pas, le chemin est faux, tu n'as pas les permissions. Les fonctions de `fs` signalent donc ce risque avec un type `Result` (« succès ou erreur »). En attendant de le maîtriser, on utilise `.expect("message")` : elle renvoie la valeur si tout va bien, sinon **arrête le programme (panic) en affichant ton message et l'erreur d'origine**. Tu comprendras précisément pourquoi, et comment faire mieux, dans le chapitre 03-error-handling.

```rust
use std::fs;

fn main() {
    let contenu = fs::read_to_string("notes.txt")
        .expect("impossible de lire notes.txt");
    println!("{}", contenu);
}
```

## 2. Lire : `read_to_string`

```rust
use std::fs;

fn main() {
    let contenu: String = fs::read_to_string("chemin/vers/fichier.txt")
        .expect("lecture impossible");
    println!("{}", contenu);
}
```

- retourne le fichier **entier** sous forme de `String` ;
- le fichier doit contenir du **texte UTF-8 valide**, sinon la fonction renvoie une erreur (pour des données binaires, utilise `fs::read`, qui renvoie un `Vec<u8>`) ;
- pratique pour les fichiers modestes (configuration, texte, notes) ;
- pour de très gros fichiers, on préférera lire par morceaux (leçons `File` et `BufReader`).

## 3. Écrire : `write`

```rust
use std::fs;

fn main() {
    fs::write("notes.txt", "ligne 1\nligne 2\n").expect("écriture impossible");
}
```

- `write` **crée** le fichier s'il n'existe pas, mais **n'en crée pas les dossiers parents** : `fs::write("sortie/a.txt", ...)` échoue si `sortie` n'existe pas ;
- ⚠️ `write` **écrase tout le fichier** s'il existe déjà. Il n'y a pas de « mode ajout » ici (on le verra avec `OpenOptions` dans la leçon `File`).

## 4. Copier, déplacer, supprimer, créer un dossier

```rust
use std::fs;

fn main() {
    fs::copy("a.txt", "b.txt").expect("copie impossible");  // renvoie le nombre d'octets copiés
    fs::rename("b.txt", "c.txt").expect("renommage");       // déplacer / renommer
    fs::remove_file("c.txt").expect("suppression");         // supprimer un fichier
    fs::create_dir_all("sortie/sous").expect("création");   // créer un dossier (et ses parents)
}
```

- `copy` écrase la destination si elle existe déjà ;
- `create_dir_all` ne renvoie pas d'erreur si le dossier existe déjà ;
- chaque appel renvoie un `Result` : `expect` en attendant le chapitre 03.

## 5. Métadonnées : `metadata`

```rust
use std::fs;

fn main() {
    let infos = fs::metadata("notes.txt").expect("fichier introuvable");

    println!("{} octets", infos.len());
    println!("dossier ? {}", infos.is_dir());
    println!("fichier ? {}", infos.is_file());
}
```

- `len()` renvoie la taille en **octets**, pas en caractères : un `é` en UTF-8 occupe 2 octets ;
- `metadata` renvoie aussi un `Result` : le fichier peut ne pas exister.

**Lien avec la leçon précédente** : `Path::exists()`, `is_dir()` et `is_file()` s'appuient sur ces informations, mais elles transforment toute erreur en `false`. `fs::metadata`, elle, te donne l'erreur.

## 6. Lister un dossier : `read_dir`

```rust
use std::fs;

fn main() {
    for entree in fs::read_dir(".").expect("dossier illisible") {
        let entree = entree.expect("entrée illisible");
        println!("{}", entree.file_name().to_string_lossy());
    }
}
```

- `read_dir` renvoie un `Result` (le dossier peut être introuvable), et **chaque entrée** est elle aussi un `Result`, d'où les deux `expect` ;
- chaque entrée est une `DirEntry` : `file_name()` renvoie le nom (sans le dossier), `path()` le chemin complet ;
- `file_name()` renvoie un `OsString`, le type de chaîne du système d'exploitation, qui n'est pas forcément de l'UTF-8 valide. `to_string_lossy()` le convertit en texte affichable (les caractères invalides sont remplacés par `�`) ;
- l'**ordre des entrées n'est pas garanti** : il dépend du système. Les entrées `.` et `..` ne sont pas listées.

## 7. Quand utiliser quoi ?

| Besoin                                | Outil                                   |
| ------------------------------------- | --------------------------------------- |
| Lire un fichier texte entier          | `fs::read_to_string`                    |
| Lire un fichier entier en octets      | `fs::read`                              |
| Écrire (ou écraser) un fichier entier | `fs::write`                             |
| Lire par morceaux ou ligne par ligne  | `File` + `BufReader` (leçons suivantes) |
| Écrire **en ajout**, sans écraser     | `OpenOptions` (leçon `File`)            |

## À retenir

- `fs::read_to_string` lit tout (en UTF-8), `fs::write` écrit tout **en écrasant**.
- `copy`, `rename`, `remove_file`, `create_dir_all` : les opérations classiques du système de fichiers.
- `metadata` donne la taille (en octets) et le type (fichier/dossier).
- `read_dir` itère sur le contenu d'un dossier, dans un ordre non garanti.
- Tout cela peut échouer : d'où `expect(...)` pour l'instant, et le chapitre 03 pour bien faire.

## À consulter

- Doc standard : [`std::fs`](https://doc.rust-lang.org/std/fs/index.html) (fonctions `read_to_string`, `write`, `copy`, `read_dir`).
- The **Rust Programming Language**, chapitre 12.2 : **Reading a File**.

Lis ces ressources **après** avoir tenté l'exercice, pas avant.

---

# Exercice

Crée un crate avec `cargo new fichiers` : toutes les opérations se feront depuis la racine de ce crate (rappelle-toi du dossier courant vu dans la leçon précédente).

## Partie 1 : écrire puis lire

1. Écris `"première ligne\nseconde ligne\n"` dans `notes.txt` avec `fs::write`.
2. Relis ce même fichier avec `fs::read_to_string` et affiche son contenu.
3. Remplace maintenant le contenu écrit par `"une seule ligne\n"`, relance le programme et vérifie avec `cat notes.txt` (ou `type` sur Windows) ce qui reste dans le fichier. Que sont devenues les deux premières lignes ?
4. Remets ensuite le contenu d'origine pour la suite de l'exercice.

## Partie 2 : métadonnées

1. Avec `fs::metadata`, affiche la taille en octets de `notes.txt` et vérifie-la avec `ls -l` (ou `dir`). Le texte compte 29 caractères visibles (retours à la ligne compris) : pourquoi la taille est-elle différente ?
2. Affiche `is_dir()` pour `"src"` et pour `notes.txt`.
3. Essaie `fs::metadata("inexistant.txt").expect("...")` : observe le panic et son message.

## Partie 3 : copier et nettoyer

1. Copie `notes.txt` vers `copie.txt` avec `fs::copy` et affiche le nombre d'octets copiés (valeur de retour). Compare-le à la taille trouvée en partie 2.
2. Renomme `copie.txt` en `archive.txt` avec `fs::rename`.
3. Supprime `archive.txt` avec `fs::remove_file`.
4. Vérifie avec `exists()` que les trois fichiers sont bien dans l'état attendu (`notes.txt` présent, `copie.txt` et `archive.txt` absents).

## Partie 4 : un dossier et son contenu

1. Crée le dossier `sortie` avec `create_dir_all`.
2. Écris `sortie/resultat.txt` (le chemin se construit avec… `join` !).
3. Liste le contenu de `sortie` avec `read_dir` et affiche le nom de chaque entrée.
4. Liste le dossier `"."` et cherche `notes.txt` dans la sortie. L'ordre d'affichage est-il celui d'`ls` ?

## Pour valider

Réponds avec tes propres mots :

- Que fait `fs::write` sur un fichier qui existe déjà ? Comment ferais-tu pour ajouter une ligne sans tout écraser ?
- Pourquoi `fs::metadata` renvoie-t-elle un `Result` (donc besoin d'un `expect`) alors que `Path::is_dir()` renvoie directement un `bool` ?
- À quel moment vaudra-t-il mieux abandonner `read_to_string` au profit d'une lecture par morceaux ?
