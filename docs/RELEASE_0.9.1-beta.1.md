# HostGates 0.9.1 bêta 1

Cette version corrige la fermeture immédiate d’IronRDP et ajoute un journal de diagnostic des connexions.

- RDP intégré (#2) — choix explicite du fournisseur cryptographique Rustls au démarrage et dans le client intégré. Corrige le plantage avant la demande de certificat lorsque ring et AWS-LC sont tous deux présents.
- RDP intégré — désactivation de la compression bulk annoncée au serveur, car le décodeur slow-path actuel ne la gère pas complètement. Corrige l’erreur de décodage bitmap reproduite avec xrdp. Ce choix peut augmenter le trafic réseau.
- RDP intégré — conservation de la raison d’erreur ou de fermeture reçue pendant la session.
- SSH (#1) — nouvelle option par session « Compatibilité SSH ancienne (SHA-1 / CBC) », désactivée par défaut, pour les anciens switches HP et équipements similaires. Elle autorise DH group14/group-exchange/group1 SHA-1, AES-CBC et HMAC-SHA1. Pour un équipement proposant uniquement ssh-rsa, cocher également l’autorisation de cette clé hôte. Ces algorithmes affaiblis doivent être réservés aux équipements qui les exigent. L’empreinte reste vérifiée.
- Journaux (#3) — Aide → Debug des connexions, également accessible depuis Paramètres. Activer le debug, reproduire la connexion, puis utiliser « Copier le diagnostic ». Événements de connexion et fermeture, étapes SSH/RDP, codes SPICE et sorties de processus externes. Le journal conserve au maximum 500 événements en mémoire, et se vide à la désactivation ou à la fermeture de l’application. Les contenus de terminal, mots de passe et tickets ne sont pas collectés. Les clients externes conservent leurs propres journaux détaillés.
- Le support Hyper-V reste en développement.

Validation sur serveur local xrdp avec certificat autosigné, affichage du bureau et entrée clavier. Compatibilité SSH ancienne testée avec un serveur local limité à SHA-1/CBC. Le modèle exact du switch HP signalé reste à valider sur le matériel concerné.

Fichiers Windows x64 (EXE et ZIP), Linux x86-64 (DEB et RPM) et empreintes SHA-256. Sous Windows, SPICE nécessite les bibliothèques Virt Viewer. Le DEB installe libspice-client-glib, le RPM la recommande selon la disponibilité des dépôts.
