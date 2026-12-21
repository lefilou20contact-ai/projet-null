const $=id=>document.getElementById(id);
let channel;
try{channel=new BroadcastChannel("project-null-display");channel.onmessage=e=>{
 const m=e.data||{};
 if(m.type==="event"){const p=m.payload||{};const name=(p.event||"SIGNAL").replaceAll("_"," ").toUpperCase();$("display-state").textContent="SIGNAL REÇU";$("display-title").textContent=name;$("display-detail").textContent=p.message||"Une anomalie a été détectée dans le complexe.";$("display-time").textContent=new Date((m.timestamp||Date.now()/1000)*1000).toLocaleTimeString("fr-FR");document.body.classList.add("active");}
 if(m.type==="connection"&&!m.connected){$("display-state").textContent="CANAL INTERROMPU";$("display-detail").textContent="La station desktop n'est plus connectée.";}
};}catch{$("display-detail").textContent="BroadcastChannel indisponible dans ce navigateur.";}
$("close").addEventListener("click",()=>window.close());