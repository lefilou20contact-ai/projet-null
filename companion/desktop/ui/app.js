const $=id=>document.getElementById(id);
let socket=null,channel=null,screens=[];
const status=$("status");
function envelope(type,payload={}){return{protocol:"project-null/1",type,id:crypto.randomUUID?crypto.randomUUID():String(Date.now()),timestamp:Math.floor(Date.now()/1000),payload};}
function setConnection(on,label){$("connect").disabled=on;$("connect").textContent=on?"COMPAGNON CONNECTÉ":"CONNECTER LE COMPAGNON";$("status").textContent=label;}
function broadcast(message){if(channel)channel.postMessage(message);}
function connect(){
 const endpoint=$("endpoint").value.trim(),code=$("pairing").value.trim();
 if(!/^wss?:\/\/[a-zA-Z0-9.:[\]-]+(?::\d{1,5})?$/.test(endpoint)){status.textContent="Adresse WebSocket invalide.";return;}
 if(!/^[0-9]{6,8}$/.test(code)){status.textContent="Le code doit contenir 6 à 8 chiffres.";return;}
 if(socket)socket.close(); channel=channel||new BroadcastChannel("project-null-display");
 status.textContent="Connexion…";
 socket=new WebSocket(endpoint);
 socket.addEventListener("open",()=>{socket.send(JSON.stringify(envelope("hello",{code,device_name:"PROJECT: NULL Desktop UI"})));status.textContent="Code envoyé, validation en cours.";});
 socket.addEventListener("message",e=>{try{const m=JSON.parse(e.data);if(m.protocol!=="project-null/1")return;
  if(m.type==="paired"){setConnection(true,"Station jumelée. Les écrans ouverts sont prêts.");broadcast({type:"connection",connected:true});}
  else if(m.type==="event"){const p=m.payload||{};$("event").textContent=(p.event||"ÉVÉNEMENT").replaceAll("_"," ").toUpperCase();$("detail").textContent=p.message||"Signal reçu depuis le jeu.";broadcast({type:"event",payload:p,timestamp:m.timestamp});}
  else if(m.type==="revoked"){setConnection(false,p.reason||"Session révoquée.");broadcast({type:"connection",connected:false});}
  else if(m.type==="status"){status.textContent=m.payload?.message||"Statut reçu.";}
 }catch{status.textContent="Message illisible.";}}); 
 socket.addEventListener("close",()=>{setConnection(false,"Connexion fermée.");broadcast({type:"connection",connected:false});socket=null;});
 socket.addEventListener("error",()=>{status.textContent="Connexion impossible. Vérifie le serveur et le code.";});
}
$("connect").addEventListener("click",connect);
$("detect").addEventListener("click",async()=>{
 const target=$("screens");target.replaceChildren();screens=[];
 try{
  if(typeof window.getScreenDetails==="function"){
   const details=await window.getScreenDetails();screens=details.screens;
   details.addEventListener("screenschange",()=>{screens=details.screens;renderScreens();});
   $("screen-status").textContent=screens.length+" écran(s) détecté(s) — autorisation accordée.";
  }else{
   screens=[{label:"Écran actuel",left:window.screen.availLeft||0,top:window.screen.availTop||0,width:window.screen.availWidth,height:window.screen.availHeight,isPrimary:true}];
   $("screen-status").textContent="API multi-écrans indisponible : ouverture manuelle sur l'écran actuel.";
  }
  renderScreens();
 }catch(error){$("screen-status").textContent="Accès refusé ou indisponible : "+error.message;}
});
function renderScreens(){
 const target=$("screens");target.replaceChildren();
 screens.forEach((screen,index)=>{
  const row=document.createElement("div");row.className="screen-row";
  const label=document.createElement("span");label.textContent=(screen.label||("Écran "+(index+1)))+" · "+screen.width+"×"+screen.height+(screen.isPrimary?" · principal":"");
  const button=document.createElement("button");button.textContent="OUVRIR LA FENÊTRE";button.className="secondary";
  button.addEventListener("click",()=>{
   const popup=window.open("/display.html","project-null-display-"+index,"popup=yes,width=900,height=650,resizable=yes");
   if(!popup){$("screen-status").textContent="Fenêtre bloquée : autorise les pop-ups pour localhost.";return;}
   const place=()=>{try{popup.moveTo(screen.left,screen.top);popup.resizeTo(screen.width,screen.height);popup.focus();}catch{}};
   popup.addEventListener("load",place,{once:true});setTimeout(place,500);
   $("screen-status").textContent="Fenêtre ouverte pour "+(screen.label||("écran "+(index+1)))+". Déplace-la ou ferme-la librement.";
  });
  row.append(label,button);target.append(row);
 });
}
window.addEventListener("pagehide",()=>{if(socket)socket.close(1000,"Control station closed");if(channel)channel.close();});