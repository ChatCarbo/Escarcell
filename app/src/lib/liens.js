import { openUrl } from '@tauri-apps/plugin-opener';

// Un lien <a target="_blank"> ne sort pas de la fenêtre de l'application : il faut demander au système
// d'ouvrir l'adresse dans le navigateur par défaut. Seules les adresses http et https sont ouvertes.
export async function ouvrirLien(ev, url) {
  ev?.preventDefault();
  if (!/^https?:\/\//i.test(url ?? '')) return;
  try {
    await openUrl(url);
  } catch (e) {
    console.error(`Lien impossible à ouvrir : ${e}`);
  }
}
