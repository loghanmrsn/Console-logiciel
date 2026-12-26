"""Profile a disposable copy of Console CIEL with the same SDL loop for both builds."""
import resource, time
import argparse, csv, io, math, os, shutil, statistics, subprocess, tempfile
from pathlib import Path
parser=argparse.ArgumentParser()
parser.add_argument("project",type=Path)
parser.add_argument("output",type=Path)
parser.add_argument("--runs",type=int,default=5)
parser.add_argument("--touch",action="store_true",help="Include the virtual pad in the rendering workload")
args=parser.parse_args()
driver=r"""
    use app::Action::*;
    // Real SDL motion events in the stationary workshop, no change to the UI.
    extern "C"{ fn SDL_PushEvent(p:*mut u64)->i32; }
    let mut iteration=0;
    let mut prev=Instant::now();
    const TAPS:&[(i32,i32)]=&[
        (55,355),(250,220),(225,194),(472,194),(350,194),(660,155),
        (225,278),(472,278),(350,278),(660,155),(660,319),(650,295),
        (350,194),(380,445),(350,194),(225,194),(640,444),(472,194),
        (650,355),(350,278),(225,278),(472,278),(640,444),(640,444),
        (55,355),(478,358)];
    loop {
        iteration+=1;
        if iteration==241 {
            let status=std::fs::read_to_string("/proc/self/status").unwrap();
            let peak=status.lines().find(|line|line.starts_with("VmHWM:")).unwrap();
            println!("{}",peak.split_whitespace().nth(1).unwrap());
            break;
        }
        if (184..=213).contains(&iteration) {
            let mut motion=[0u64;7];motion[0]=0x400;motion[2]=(iteration as u64)<<32;
            unsafe {SDL_PushEvent(motion.as_mut_ptr());}
        }
        let start = Instant::now();
"""
inject=r"""
        let mut dir=V::default();
        let mut changed=changed;
        let mut event=|action|{app.action(action);changed=true;};
        let scene=match iteration{
            2=>{event(Confirm);"launch"},
            6..=125=>{dir=V(if (iteration-6)/30%2==0{1.}else{-1.},0.);"city"},
            126..=155=>"idle_square",
            156=>{app.game.restore(V(560.,1310.),Face::Up);changed=true;"approach"},
            157..=176=>{event(Space); if iteration%2==1{
                assert_eq!(app.game.stay.zone,Zone::Hardware);
                if iteration==157 {"first_entry"}else{"repeat_entry"}
            }else{assert_eq!(app.game.stay.zone,Zone::Place);"exit"}},
            177=>{event(Space);app.game.restore(V(376.,532.),Face::Up);"setup"},
            178=>{event(Space);assert!(app.activity.as_ref().unwrap().bench.is_some());"ram_open"},
            179..=183=>"warm",
            184..=213=>"idle_motion",
            214=>{assert!(app.activity.is_some());"ready"},
            215..=240=>{
                let (x,y)=TAPS[iteration as usize-215];
                event(Click(x,y));
                if iteration==240 {
                    assert!(app.activity.as_ref().unwrap().won);
                    "ram_save"
                }else{"ram_tap"}
            }
            _=>"warm",
        };
        let mut rendered=false;
        let mut texture_us=0u128;
"""
with tempfile.TemporaryDirectory() as tmp:
    work=Path(tmp)
    assert args.runs > 0
    for name in ("src","assets"):shutil.copytree(args.project/name,work/name)
    for name in ("Cargo.toml","Cargo.lock"):shutil.copy(args.project/name,work/name)
    p=work/"src/main.rs"
    src=p.read_text()
    marker="    loop {\n        let start = Instant::now();"
    assert marker in src and '            water_visible = art.render' in src and '            s.present();' in src
    src=src.replace(marker,driver).replace("        app.apply_display(",inject+"        app.apply_display(")
    src=src.replace("let (dir, fast, changed) = s.input", "let (_dir, fast, changed) = s.input")
    src=src.replace("            water_visible = art.render", "            rendered=true;\n            water_visible = art.render")
    src=src.replace('            s.present();','''            s.present();
            texture_us=TEXTURE_US.swap(0,std::sync::atomic::Ordering::Relaxed) as u128;''')
    end = "        // Avoid accumulating sleep jitter." if "// Avoid accumulating sleep jitter." in src else "        std::thread::sleep("
    src=src.replace(end,'''        let done=Instant::now();
        println!("{},{},{},{},{},{}",iteration,scene,rendered as u8,(done-start).as_micros(),(done-prev).as_micros(),texture_us);
        if rendered {prev=done;}
''' + end)
    src=src.replace('mod activities;', 'mod activities;\nstatic TEXTURE_US:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);')
    # Time only the work that blocks entry, including any wait for a decoder.
    start="        if self.room.is_none() && zone != Zone::Place {"
    end="        let playing = app.page == Page::Play;"
    assert src.count(start)==1 and src.count(end)==1
    src=src.replace(start, "        let room_timer=Instant::now();\n"+start)
    src=src.replace(end, "        if zone!=Zone::Place {TEXTURE_US.store(room_timer.elapsed().as_micros() as u64,std::sync::atomic::Ordering::Relaxed); }\n"+end)
    p.write_text(src)
    env=dict(os.environ,XDG_CONFIG_HOME=str(work/"config"),XDG_CACHE_HOME=str(work/"cache"),CARGO_TARGET_DIR=str(work/'target'),SDL_RENDER_DRIVER='software',SDL_VIDEODRIVER='x11')
    subprocess.run(['cargo','build','--release','--offline','--locked'],cwd=work,env=env,check=True)
    records=[]
    costs=[]
    for i in range(args.runs):
        data=work/f'data{i}'/'console-ciel-rust';data.mkdir(parents=True)
        (data/'profil-0000000000000001.ciel').write_text('CIEL PROFILE 1\nid=0000000000000001\nname=Test\nx=2610\ny=1780\nface=down\n')
        (data/'session.ciel').write_text('CIEL SESSION 1\nactive=0000000000000001\n')
        if args.touch:
            (data/'tactile.ciel').write_text('CIEL TOUCH 1\nenabled=true\nvisible=true\nsize=1\nopacity=1\n')
        usage=resource.getrusage(resource.RUSAGE_CHILDREN)
        started=time.monotonic()
        result=subprocess.run([work/'target/release/console-ciel'],env=dict(env,XDG_DATA_HOME=str(data.parent)),capture_output=True,text=True,timeout=45)
        elapsed=time.monotonic()-started
        used=resource.getrusage(resource.RUSAGE_CHILDREN)
        cpu=used.ru_utime+used.ru_stime-usage.ru_utime-usage.ru_stime
        if result.returncode:raise RuntimeError(result.stderr)
        rows=list(csv.reader(io.StringIO(result.stdout)))
        peak=int(rows.pop()[0])/1024
        costs.append([i+1,round(elapsed,3),round(cpu,3),round(100*cpu/elapsed,2),round(peak,2)])
        assert len(rows)==240 and sum(row[1]=='city' for row in rows)==120
        # A late wakeup can leave less than one tick before the next deadline.
        # Count idle cycles, but do not report them as presented frames.
        assert any(row[1]=='city' and row[2]=='1' for row in rows)
        records.extend([[i+1]+r for r in rows])
        print(f'Run {i+1} OK',flush=True)
    with args.output.with_suffix('.resources.csv').open('w') as f:
        writer=csv.writer(f)
        writer.writerow(['run','wall_s','cpu_s','cpu_percent_one_core','peak_rss_mib'])
        writer.writerows(costs)
    print("Resource medians:",[statistics.median(c) for c in list(zip(*costs))[1:]])
    with args.output.open('w') as f:
        writer=csv.writer(f)
        writer.writerow(['run','iteration','scene','rendered','work_us','interval_us','texture_us'])
        writer.writerows(records)
for scene in ('city','idle_square','approach','first_entry','repeat_entry','exit','ram_open','idle_motion','ram_tap','ram_save'):
    sample=[row for row in records if row[2]==scene]
    def metrics(j):
        a=sorted(int(r[j])/1000 for r in sample if j!=5 or (r[1]!="6" and r[3]=="1"))
        return f'{statistics.median(a):.3f}/{a[math.ceil(.95*len(a))-1]:.3f}'
    print(scene,len(sample),'draws',sum(int(r[3]) for r in sample),'work(ms)',metrics(4),'texture',metrics(6),'interval',metrics(5) if scene=='city' else '-')
