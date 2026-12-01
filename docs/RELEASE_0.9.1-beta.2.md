# HostGates 0.9.1 bêta 2

Version de test Windows et Linux. Hyper-V reste en développement.

- RDP intégré : presse-papiers texte Unicode bidirectionnel, sur Windows et Linux. Copier dans la session distante met le texte à disposition localement ; coller dans l'onglet envoie le texte au serveur après négociation du presse-papiers. Limite de 1 Mio ; images et fichiers non pris en charge.
- RDP intégré : activation du son distant via IronRDP et le périphérique audio local. Le serveur doit autoriser la redirection audio.
- Options RDP par session : presse-papiers, son et imprimantes. Les imprimantes nécessitent MSTSC sous Windows ou FreeRDP sous Linux : cocher cette option ouvre explicitement le client externe. L'impression intégrée dans IronRDP n'est pas disponible.
- SSH ancien : le journal précise lorsque la compatibilité du transport est activée mais que la clé hôte `ssh-rsa` reste désactivée. Certains switches HP nécessitent les deux options. Elles restent désactivées par défaut et se règlent par session.
- Conservation des correctifs bêta 1 : initialisation TLS, réception des bitmaps RDP et journal de connexion activable dans Aide → Debug des connexions.
- Les nouvelles options sont traduites dans les 12 langues de l'application.

Les options se trouvent dans la configuration de la connexion, sous Options RDP. Les tests automatisés ne remplacent pas un essai du son et de l'impression sur votre serveur et vos périphériques.

Les fichiers EXE/ZIP sont pour Windows x64, les DEB pour Debian/Ubuntu amd64 et les RPM pour Rocky/RHEL/Fedora x86_64. Les sommes SHA-256 permettent de vérifier les téléchargements. SPICE reste disponible ; Hyper-V est expérimental.
