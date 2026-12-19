// Offline asset packing. From rust-ciel run "node tools/rooms.mjs" with
// ImageMagick 6 and the original CC0 WebP furniture from school_realism.
// Positions in Godot units, transcribed from school_layout.gd and school_ateliers.gd.
import { readFileSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
const base='../console-ciel/assets/art/school_realism/';
const atlas=JSON.parse(readFileSync(base+'manifest.json')).sprites;
const output='assets/rooms/';
const ink='#365061', sage='#326762';
let args, shapes, w, h, id;
function rect(x,y,a,b,c) {
  args.push('-fill',c,'-draw',`rectangle ${x},${y} ${x+a-1},${y+b-1}`);
}
function text(x,y,label,size=22,col=ink) {
  args.push('-fill',col,'-pointsize',String(size),'-draw',`text ${x},${y} '${label}'`);
}
function solid(x,y,a,b) {
  shapes.push([x+a/2,y+b/2,a/2,b/2,y+b,'-',0,0].join(' '));
}
function wall(x,y,a,b) {
  solid(x,y,a,b);
  rect(x+6,y+7,a,b,'#b4bdbd');rect(x,y,a,b,'#95a4a4');rect(x,y,a-3,b-4,'#fafbf8');
}
function begin(name,width,height,tone='#d5dad8') {
  id=name; w=width; h=height;
  args=['-size',w+'x'+h,'xc:'+tone,'-font','DejaVu-Sans-Bold'];shapes=[];
  for(let i=400;i<h-64;i+=480)rect(64,i,w-128,2,'#bfc9c9');
  for(let i=600;i<w-64;i+=640)rect(i,64,2,h-128,'#bfc9c9');
  wall(40,40,w-80,24);wall(40,h-64,w-80,24);wall(40,64,24,h-128);wall(w-64,64,24,h-128);
  for(let i=160;i<w-340;i+=490) {
    rect(i,66,260,32,'#879da7');rect(i+4,70,252,20,'#dff0f4');
    for(let j=1;j<3;j++)rect(i+85*j,68,6,25,'white');
  }
}
function prop(kind,x,y,a,b) {
  const sprite=atlas[kind+'_'+a+'x'+b];
  const [dx,dy]=sprite.rect;
  args.push(base+sprite.file,'-geometry',`+${x+dx}+${y+dy}`.replaceAll('+-','-'),'-composite');
  solid(x,y,a,b);
}
function door(x,y,label,side=false) {
  const a=side?32:200,b=side?180:32;
  rect(x-a/2,y-b/2,a,b,ink);rect(x-a/2+5,y-b/2+5,a-10,b-10,'#7b9fa7');
  rect(x-2,y-2,5,5,'#fff2b0');
  if(side)text(x<400?x+36:x-230,y-106,label,21);
  else text(x-85,y<300?y+66:y-42,label,21);
}
function done() {
  const prefix=output+id;
  // Limit maximum texture size for the Raspberry Pi renderer.
  execFileSync('convert',[...args,'-resize','1920x1536>','-strip','PNG24:'+prefix+'.png']);
  writeFileSync(prefix+'.txt',shapes.join('\n')+'\n');
}
begin('school_passage',3000,700);
door(60,350,'ACCUEIL',true);
for(const [x,y,label] of [[1400,65,'1   BAC PRO CIEL'],[2150,65,'2   2TNE'],[900,635,'3   RÉUNION'],[1750,635,'4   CYBER'],[2700,65,'5   BTS FED']])door(x,y,label);
for(let x=360;x<2800;x+=400)rect(x,346,180,7,'#8eacae');
text(260,300,'ATELIERS   >',29);done();
begin('school_hall',1000,1800);
door(940,700,'CÂBLAGE',true);door(500,1736,'SALLE CYBER');text(260,220,'LYCÉE LOUISE MICHEL',32);
for(let y=320;y<1490;y+=120){rect(74,y,40,115,'#869ead');rect(94,y+45,10,20,'#41576b');}
done();
begin('school_workshop',2600,1800);
prop('printer3d',250,300,420,150);prop('laptop_bench',950,300,480,150);
prop('electronics',250,750,420,150);prop('cyber_desk',1000,750,320,110);
prop('rack',1630,305,120,80);prop('mezzanine',210,130,1220,80);
prop('training_panel',1810,340,420,90);prop('regulation_panel',1810,800,420,110);
prop('parts_cabinet',240,1320,360,100);
for(const y of [550,1180])prop('steel_column',2320,y,48,48);
door(60,720,'CITY CIEL',true);door(1300,1736,'COULOIR');
text(980,1350,'ATELIER 1     /     BAC PRO CIEL',36);done();
begin('school_network_lab',2200,1600);
wall(1460,160,28,330);wall(1460,1040,28,260);
for(const x of [260,840])for(const y of [500,930]){
  prop('cyber_desk',x,y,320,110);prop('chair',x+30,y+150,70,40);
}
prop('network_console',1560,650,420,160);
for(const x of [1780,1970])prop('rack',x,315,120,80);
prop('whiteboard',550,200,600,30);
door(1000,1536,'ATELIER CIEL');text(700,1260,'CITY CIEL     /     IPv4  +  IPv6',32);done();
begin('school_cyber',2000,1400);
wall(1605,440,18,500);
for(const y of [360,690])for(const x of [250,760,1270]){
  prop('cyber_desk',x,y,320,110);prop('chair',x+30,y+145,70,40);
}
for(const x of [1490,1670])prop('rack',x,185,120,80);
prop('whiteboard',580,120,520,30);rect(180,120,180,45,ink);text(210,152,'CYBER',24,'white');solid(180,120,180,45);
prop('measurement_bench',1690,590,210,110);prop('parts_cabinet',1650,850,250,80);
door(1000,1336,'ACCUEIL');door(1936,1100,'COULOIR',true);done();
begin('school_tne',2400,1600);
for(const x of [730,1450])wall(x,185,20,330);
for(const x of [260,980,1700]){
  prop('training_panel',x,290,420,90);prop('tools_bench',x,650,440,150);prop('stool',x+40,850,48,42);
}
prop('parts_cabinet',1740,1120,360,100);prop('electronics',260,1120,420,150);
door(1200,1536,'COULOIR');text(950,1150,'2TNE    /    SYSTÈMES',32);done();
begin('school_meeting',1800,1300);
prop('meeting_board',570,150,650,30);prop('cyber_desk',170,380,320,110);
prop('chair',210,525,70,40);prop('bookcase',160,850,280,90);
for(const x of [670,1190])for(const y of [470,800]){
  prop('meeting_table',x,y,300,140);
  for(const dx of [30,190])prop('chair',x+dx,y+175,70,40);
}
door(900,1236,'COULOIR');done();
begin('school_fed',2400,1700);
for(const x of [730,1470])wall(x,185,22,370);
for(const x of [230,970,1710])prop('regulation_panel',x,310,420,110);
prop('hydraulic_bench',1700,770,420,180);prop('tools_bench',230,720,440,150);
prop('cyber_desk',230,1160,320,110);prop('meeting_table',920,1110,420,160);
for(const x of [950,1180])prop('chair',x,1310,70,40);
prop('parts_cabinet',1770,1220,360,100);door(1200,1636,'COULOIR');done();
// New shop interiors. The original town contains street facades only.
for(const [name,title,accent] of [
  ['hardware','INFORMATIQUE','#236263'],['storage','SERVEURS','#465883'],['ethernet','RÉSEAU','#8c583d'],
  ['bakery','BOULANGERIE','#9c6439'],['grocery','ÉPICERIE','#568266'],['pharmacy','PHARMACIE','#197759'],
  ['post','LA POSTE','#91652b'],['cafe','CAFÉ DES AMIS','#87494c'],['mayor','MAIRIE','#374a71'],
  ['media','MÉDIATHÈQUE','#376874'],['library','BIBLIOTHÈQUE','#785443'],['flowers','FLEURISTE','#884566'],['restaurant','RESTAURANT','#53614c']]){
  begin(name,1400,920,'#e7e4da');
  rect(310,115,780,88,accent);text(700-title.length*12,173,title,38,'white');
  rect(570,625,260,212,accent);rect(578,633,244,196,'#c6d3ce');
  for(const x of [216,864]){
    if(name==='hardware')prop(x===216?'laptop_bench':'electronics',x-40,305,x===216?480:420,150);
    else if(name==='storage')for(const dx of [-60,90,240])prop('rack',x+dx,370,120,80);
    else if(name==='ethernet')prop('network_console',x-50,300,420,160);
    else if(['mayor','media'].includes(name)){prop('cyber_desk',x,320,320,110);prop('chair',x,495,70,40);}
    else if(name==='library'){for(const y of [300,565])prop('bookcase',x,y,280,90);}
    else if(['restaurant','cafe'].includes(name)){prop('meeting_table',x,360,300,140);for(const dx of [0,205])prop('chair',x+dx,540,70,40);}
    else {
      rect(x-8,322,350,180,'#b99b80');rect(x,325,334,149,'#f8e9d2');solid(x-8,322,350,180);
      for(let j=0;j<8;j++){
        const a=x+12+j%4*80,b=337+Math.floor(j/4)*66;
        if(name==='flowers'||name==='grocery'){
          for(let k=0;k<6;k++)args.push('-fill', ['#539468','#739749','#c05d58','#db9938',accent,'#f5cb6b'][k],'-draw',`circle ${a+k%3*17+10},${b+Math.floor(k/3)*18+14} ${a+k%3*17+24},${b+Math.floor(k/3)*18+14}`);
        } else if(name==='bakery'){
          args.push('-fill','#d49343','-draw',`roundrectangle ${a},${b} ${a+61},${b+37} 18,18`);
          for(let k=0;k<3;k++)rect(a+12+14*k,b+8,5,21,'#ffeaba');
        } else {rect(a,b,62,46,'white');rect(a+4,b+5,53,8,accent);rect(a+6,b+22,30,4,'#71919a');}
      }
    }
  }
  door(700,854,'SORTIE');done();
}
