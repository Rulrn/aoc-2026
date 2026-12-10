use std::{cmp::Reverse, collections::HashMap, time::Instant};

// order is roygbv

fn compute_distance(prog: &str) -> i32 {
    let keys = HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]);

    let mut res = 0;
    let mut curr = 'r';

    for c in prog.chars() {
        let dist = ((keys[&c] - keys[&curr] - 1) as i32).rem_euclid(6) + 1;

        res += dist;
        curr = c;
    }

    res
}

fn rearange_prog(prog: &str) -> String {
    // NOTE we put r at the max, since we knonw we start at r
    let keys = HashMap::from([('r', 7), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]);

    // count how many letters we have in prog, then construct another prog
    // with the following order : roygbv
    let counts = prog.chars().fold(HashMap::new(), |mut h, c| {
        *h.entry(c).or_insert(0) += 1;
        h
    });

    let mut res = String::new();

    let mut keys_sorted: Vec<_> = keys.keys().copied().collect();

    keys_sorted.sort_by_key(|k| Reverse(keys[k]));

    for k in keys_sorted {
        if counts.contains_key(&k) {
            for _ in 1..=counts[&k] {
                res.push(k)
            }
        }
    }

    res
}

pub fn run() {
    println!("Day 2");

    let prog = "ryyrbvbrorovryoboroborobvyvvvyyryvroyrboooyyooovbrroroobororrobobooyobrvobyovorovbrvbborvoobvroorrvroyoovvbbvooorrvobyvobvyrobbobrrbyorovbyvrbrrbooryyryrrrrovoyooorrboboyvyorbbooorvborvyyborbboroyrvrrrovrboorrovbrvbrobbvbrrrroorovvoyrrbvoorovvoboorvrrboooybrbrrrooorryrooorbryrorovyyryoyrvrrobbbbovvvorrooroyorovoyryvbvobrbvyorobvyvvyrovrrvvbvbyovvyorrrbyrybyrrrvrrovrovorryoyyrryoorbobrrvovyvrbobrvbvrobrovrbbyoryyoobvorrvboybbobrroyvorooyyovrbbvbyovovooyvbrobobbbyybbrvvrvyrrobbbooovoyovrovbobyvvyrooobyrbvrobvooybvbborooryrbbrvbybrrbroorvbyyyrbvrbyororyrryrrrroyoorryvvyoorbovrvrvbyryvboboroorovvbyryoboroobbbybbovyvorbrvorooovyrbbvoyobvrvvboorroooyyrrbrobyvvbobryorybrbbrrborvybrbroovrbvvrvbvrvrrobovvovoyrrrbyryvooyrobvrboroororovorvrrrorvyoorovvbvrborbrbobrovobvybrovvbboyoooyroorrvroyryvbvoorvbbrbbbbyyryyrovyybororbbrrovvrrvvrrvryoyorororoobvbrboobvvyrbyvbrvrorbvoyyoorovbvybbyoyrrrbvvyvvvboorrrvoyryrvrrrybbvyoybrbbvrvyoobybovroboovororyrbrrboyyvyobrvvvorbobbvybryobrybvooobvroobrrorvyryvobooovbrobrrrvrbyrbbrrvorvvryoyrrrorbvbrbbbovroyvoorooorbvybbobvyyryrvovobrbboy";

    // compute distance
    println!("COMPUTE DSITANCE, Testing on some data:");

    let tests = vec!["roygbv", "vbgyor", "vvvvvv"];
    for t in tests {
        println!("{}: {}", t, compute_distance(t))
    }

    println!("prog: {}", compute_distance(prog));

    // rearange
    println!("WITH REARANGEMENT, Testing on some data:");
    let tests = vec!["rybryb", "vrvbvg", "groovyyoyo", "roygbvroygbvroygbv"];
    for t in tests {
        println!("{}: {}", t, compute_distance(rearange_prog(t).as_str()))
    }

    println!("prog: {}", compute_distance(rearange_prog(prog).as_str()));
}
