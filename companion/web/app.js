/* UI foundation only. Transport is deliberately not simulated: the game-side
   pairing server must be implemented before a connection can be claimed. */
const $=id=>document.getElementById(id);
const status=$('status');
$('connect').addEventListener('click',()=>{
 const code=$('pairing').value.trim();
 if(!/^\d{6,8}$/.test(code)){status.textContent='Code invalide : saisis 6 à 8 chiffres.';return;}
 status.textContent='Serveur compagnon non encore intégré. Aucun faux état connecté ne sera affiché.';
});
$('ack').addEventListener('click',()=>{status.textContent='Aucun événement actif.';});
$('disconnect').addEventListener('click',()=>{status.textContent='Aucune session réseau ouverte.';});
