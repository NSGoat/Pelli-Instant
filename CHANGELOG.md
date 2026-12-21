# Changelog

What changes from one version of Pelli Instant to the next. Each section
becomes the text of its GitHub release and the `notes` of `latest.json`: the
in-app announcement of a new version shows its first points, in English, or
in French from the `Français` block.

## 1.2.0 — 2026-12-21

- **New: the AI advisor, with Plus.** A frank opinion on every photo: what makes it work, what holds it back, and a conversation to ask it why. It runs on your computer, even offline: your photos are never sent.
- **Check the eyes without zooming**: in the loupe, a large close-up of the main face beside portrait photos. V switches between the eyes, the face and the whole head; ⇧V goes to the next face.
- **Pelli Instant now speaks 20 languages**: Japanese, Korean, Chinese (Simplified and Traditional), Russian, Ukrainian, Turkish, Czech, Finnish, Danish and Norwegian join the list. AI search also understands Chinese and Russian.
- The confirmation of a mark no longer covers the photo: it shows at the bottom of the screen and goes away when you undo.
- More reliable updates on Windows.
- The advisor is installed from *Settings → AI advisor* (a 3.4 GB download). It takes a few seconds per photo on a Mac with Apple silicon or a PC with a graphics card, and longer on the processor alone.

<details><summary>Français</summary>

- **Nouveau : le conseiller IA, avec Plus.** Un avis franc sur chaque photo : ce qui fonctionne, ce qui la dessert, et une conversation pour lui demander pourquoi. Il tourne sur votre ordinateur, même hors ligne : vos photos ne sont jamais envoyées.
- **Vérifiez les yeux sans zoomer** : dans la loupe, un grand gros plan du visage principal à côté des photos en portrait. V passe des yeux au visage puis à la tête entière ; ⇧V passe au visage suivant.
- **Pelli Instant parle maintenant 20 langues** : le japonais, le coréen, le chinois (simplifié et traditionnel), le russe, l'ukrainien, le turc, le tchèque, le finnois, le danois et le norvégien rejoignent la liste. La recherche IA comprend aussi le chinois et le russe.
- La confirmation d'une note ne recouvre plus la photo : elle s'affiche en bas de l'écran et disparaît quand vous annulez.
- Des mises à jour plus fiables sur Windows.
- Le conseiller s'installe depuis *Réglages → Conseiller IA* (un téléchargement de 3,4 Go). Il prend quelques secondes par photo sur un Mac Apple Silicon ou un PC avec carte graphique, et plus longtemps sur le processeur seul.

</details>

## 1.1.3 — 2026-12-16

- **On Windows, Pelli Instant now opens on computers without Microsoft's Visual C++ runtime.** It installed, then didn't start, with *MSVCP140.dll was not found* (or MSVCP140_1.dll): the runtime is now installed with the app. If the previous version didn't open, download this one and install it over it.
- On Mac, the window buttons (close, minimise, zoom) are in line with the logo and the other controls of the top bar.
- *Settings → Privacy* is simpler: what never leaves your computer, and the usage statistics switch. The list of what is sent stays in the README.
- In a folder with no RAW files, the export now points to what is available: copy the selection to a folder, send it to Pelli or put the rejects aside.

<details><summary>Français</summary>

- **Sur Windows, Pelli Instant s'ouvre maintenant sur les ordinateurs sans le runtime Visual C++ de Microsoft.** Il s'installait, puis ne démarrait pas, avec *MSVCP140.dll est introuvable* (ou MSVCP140_1.dll) : le runtime est maintenant installé avec l'app. Si la version précédente ne s'ouvrait pas, téléchargez celle-ci et installez-la par-dessus.
- Sur Mac, les boutons de la fenêtre (fermer, réduire, agrandir) sont alignés sur le logo et les autres commandes de la barre du haut.
- *Réglages → Confidentialité* est plus simple : ce qui ne quitte jamais votre ordinateur, et l'interrupteur des statistiques d'utilisation. La liste de ce qui est envoyé reste dans le README.
- Dans un dossier sans RAW, l'export indique maintenant ce qui est disponible : copier la sélection dans un dossier, l'envoyer vers Pelli ou ranger les rejets à part.

</details>

## 1.1.2 — 2026-12-03

- In the review, the ← → arrows keep going through the photos after a click on a tab (Selected, To review, Rejected, All): they no longer switch tabs until you click in the photos.

<details><summary>Français</summary>

- Dans la revue, les flèches ← → continuent de faire défiler les photos après un clic sur un onglet (Sélectionnées, À vérifier, Rejetées, Toutes) : elles ne changent plus d'onglet tant qu'on n'a pas cliqué dans les photos.

</details>

## 1.1.1 — 2026-11-26

- **Maximum precision now installs on Windows, and on the Macs where it failed.** It downloaded, then stopped at the preparation step on every Windows computer and on some Macs: one of its models gave results that depended on the processor, wrong on many of them. It is replaced by its full-precision version, exact on every processor (the pack is now about 1 GB instead of 777 MB). If Maximum precision was already installed, *Settings → Analysis* offers to download the new file (347 MB); until then analyses run in Standard, and the previous files stay on disk until the new one is checked.
- When Maximum precision cannot work on a computer, the app now says so clearly instead of "The download failed", and no longer tries again at every launch. *Try again* downloads the faulty file again.
- The app keeps a log file (`pelli-instant.log`, in `~/Library/Logs/io.pelli.instant` on Mac and `%LOCALAPPDATA%\io.pelli.instant\logs` on Windows) about Maximum precision, its models and updates, to help us when something goes wrong: no photo or folder name, no user name, no licence.
- With usage statistics on, a failed installation of Maximum precision is reported anonymously (the step, the error code and the model only).
- After each completed sort, the free version shows a light dialog on the way to the review: follow Pelli on Instagram, or leave a star on GitHub. Closing it, however you do, goes straight on to the review, and Pelli Instant Plus removes it.

<details><summary>Français</summary>

- **La précision maximale s'installe maintenant sur Windows, et sur les Mac où elle échouait.** Elle se téléchargeait, puis s'arrêtait à l'étape de préparation sur tous les PC Windows et sur certains Mac : un de ses modèles donnait des résultats qui dépendaient du processeur, faux sur beaucoup d'entre eux. Il est remplacé par sa version en pleine précision, exacte sur tous les processeurs (le pack fait maintenant environ 1 Go au lieu de 777 Mo). Si la précision maximale était déjà installée, *Réglages → Analyse* propose de télécharger le nouveau fichier (347 Mo) ; en attendant, les analyses se font en Standard, et les anciens fichiers restent sur le disque jusqu'à ce que le nouveau soit vérifié.
- Quand la précision maximale ne peut pas fonctionner sur un ordinateur, l'app le dit clairement au lieu de « Le téléchargement a échoué », et ne réessaie plus à chaque lancement. *Réessayer* télécharge à nouveau le fichier en cause.
- L'app tient un fichier journal (`pelli-instant.log`, dans `~/Library/Logs/io.pelli.instant` sur Mac et `%LOCALAPPDATA%\io.pelli.instant\logs` sur Windows) sur la précision maximale, ses modèles et les mises à jour, pour nous aider quand quelque chose ne va pas : aucun nom de photo ni de dossier, ni nom d'utilisateur, ni licence.
- Avec les statistiques d'utilisation activées, l'échec de l'installation de la précision maximale est signalé anonymement (l'étape, le code d'erreur et le modèle seulement).
- Après chaque tri terminé, la version gratuite affiche une fenêtre légère au passage vers la revue : suivre Pelli sur Instagram, ou laisser une étoile sur GitHub. La fermer, de n'importe quelle façon, mène directement à la revue, et Pelli Instant Plus la retire.

</details>

## 1.1.0 — 2026-11-17

- **Send your selection to a Pelli gallery**, straight from the export: a new gallery named after the shoot, one folder per moment, the camera JPEGs (never the RAW files). Sign in with Pelli, or try Pelli free for 15 days.
- **Detailed statistics with Plus**: your keep rate month by month, why photos were rejected, how often you changed the AI's call, your cameras, bursts, the measured speed and every shoot. Calculated on your computer, never sent.
- The free version shows the photos you sorted and your shoots in the new Statistics view.
- A gallery upload goes on in the background, with its progress in the title bar.
- Sending to Pelli keeps a single copy of each photo in memory.
- A new installer: on Mac, a window that shows where to drag Pelli Instant; on Windows, Pelli Instant's image on the first and last pages.

<details><summary>Français</summary>

- **Envoyez votre sélection vers une galerie Pelli**, directement depuis l'export : une nouvelle galerie au nom de la séance, un dossier par moment, les JPEG de l'appareil (jamais les RAW). Connectez-vous avec Pelli, ou essayez Pelli gratuitement pendant 15 jours.
- **Statistiques détaillées avec Plus** : votre taux de sélection mois par mois, les raisons des rejets, la part des choix de l'IA que vous avez modifiés, vos boîtiers, les rafales, la vitesse mesurée et chaque séance. Calculées sur votre ordinateur, jamais envoyées.
- La version gratuite montre vos photos triées et vos séances dans la nouvelle vue Statistiques.
- L'envoi vers une galerie continue en arrière-plan, avec son avancement dans la barre du haut.
- L'envoi vers Pelli ne garde qu'une copie de chaque photo en mémoire.
- Un nouvel installeur : sur Mac, une fenêtre qui montre où glisser Pelli Instant ; sur Windows, l'image de Pelli Instant sur la première et la dernière page.

</details>

## 1.0.1 — 2026-11-17

- **Not enough disk space? The app now says so**, with the space needed: when downloading the Maximum precision, during an analysis or an export.
- **"See the selection"** at the end of a sort.
- **With Plus, usage statistics are linked to your licence or your Pelli account**; the free version stays anonymous. Turned off in Settings › Privacy, nothing is sent.

<details><summary>Français</summary>

- **Plus assez d'espace disque ? L'app le dit clairement**, avec la place nécessaire : au téléchargement de la précision maximale, pendant une analyse ou un export.
- **« Voir le tri »** à la fin d'un tri.
- **Avec Plus, les statistiques d'usage sont associées à votre licence ou à votre compte Pelli** ; la version gratuite reste anonyme. Désactivées dans Réglages › Confidentialité, rien n'est envoyé.

</details>

## 1.0.0 — 2026-11-17

- **Free and unlimited, no account.** Sort as many shoots as you like with the Standard precision, 100% on your computer.
- **Pelli Instant Plus**, 25 € (or $25) once per computer: the Maximum precision, AI search and no Pelli promotion. Included with Pelli Pro and Ultra.
- **Lightroom:** colour labels in your Lightroom's language, and selected or rejected photos arrive flagged Picked or Rejected (Lightroom Classic 13.2 and later).
- **Faster review:** walk through a burst with ⌥← ⌥→ without unstacking it, choose its best frame with S, full screen with F. The loupe bar no longer covers the photo.
- **New versions announced** in the middle of the window, and a new welcome tour with real photos.
- A "See all" view of your projects; the cover of a stack is its best frame; the frames of a burst follow the grid's sort.
- Anonymous usage statistics (never a photo or a file name), turned off in Settings › Privacy.

<details><summary>Français</summary>

- **Gratuit et illimité, sans compte.** Triez autant de séances que vous voulez en précision Standard, 100 % sur votre ordinateur.
- **Pelli Instant Plus**, 25 € une fois par ordinateur : la précision maximale, la recherche IA et aucune promotion Pelli. Inclus avec Pelli Pro et Ultra.
- **Lightroom :** étiquettes de couleur dans la langue de votre Lightroom, et photos marquées Retenue ou Rejetée (Lightroom Classic 13.2 et suivants).
- **Revue plus rapide :** parcourez une rafale avec ⌥← ⌥→ sans la dépiler, choisissez la meilleure avec S, plein écran avec F. La barre de la loupe ne cache plus la photo.
- **Les nouvelles versions s'annoncent** au milieu de la fenêtre, et un nouvel accueil avec de vraies photos.
- Une vue « Tout voir » de vos projets ; la couverture d'une pile est sa meilleure photo ; les photos d'une rafale suivent le tri de la grille.
- Statistiques d'usage anonymes (jamais une photo ni un nom de fichier), désactivables dans Réglages › Confidentialité.

</details>

## 0.1.1 — 2026-11-07

- Easier review of bursts, ratings visible on the grid, and the stars given in the camera kept.
- No longer asks for model files that do not exist.

## 0.1.0 — 2026-11-07

- First public release: AI photo culling on your computer, for Mac (Apple Silicon) and Windows.
