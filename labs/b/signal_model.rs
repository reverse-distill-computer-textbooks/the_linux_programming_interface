fn simulate(trace: &[u8]) -> (String,String) {
    let (mut blocked, mut seen) = (false, [false;2]);
    let mut delivered = String::new();
    for &event in trace {
        match event {
            b'B' => blocked = true,
            b'U' => {
                for (i, slot) in seen.iter_mut().enumerate() {
                    if *slot { delivered.push((b'a' + i as u8) as char); *slot=false; }
                }
                blocked = false;
            },
            e if blocked => seen[(e-b'a') as usize] = true,
            e => delivered.push(e as char),
        }
    }
    let pending = [b'a',b'b'].into_iter().filter(|&e| seen[(e-b'a') as usize])
        .map(char::from).collect();
    (delivered,pending)
}
fn oracle(trace: &[u8]) -> (String,String) {
    let mut delivered = String::new();
    let mut cursor = 0;
    while cursor < trace.len() {
        let e=trace[cursor];
        if e != b'B' {
            if e != b'U' { delivered.push(char::from(e)); }
            cursor+=1; continue;
        }
        let tail=&trace[cursor+1..];
        let end=tail.iter().position(|&e|e==b'U').unwrap_or(tail.len());
        let unique:String=[b'a',b'b'].into_iter()
            .filter(|x|tail[..end].contains(x)).map(char::from).collect();
        if end==tail.len(){return (delivered,unique);}
        delivered.push_str(&unique);
        cursor+=end+2;
    }
    (delivered,String::new())
}
fn main(){
    assert_eq!(simulate(b"BaabUa"),
               ("aba".into(),"".into()));
    assert_eq!(simulate(b"BaaBb"),("".into(),"ab".into()));
    let mut cases=0;
    for n in 0..8 {
        for mut code in 0..4usize.pow(n) {
            let mut trace=vec![0;n as usize];
            for e in &mut trace{*e=b"BUab"[code%4]; code/=4;}
            assert_eq!(simulate(&trace),oracle(&trace));
            cases+=1;
        }
    }
    println!("coalesced_then_delivered=aba");
    println!("pending_while_blocked=ab");
    println!("trace_cases={cases}");
}
