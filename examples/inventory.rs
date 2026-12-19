#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind { Washer, Bolt }

struct CountInventory { kind: Kind, zone: usize }

fn evaluate(query: &CountInventory, items: &[(usize,Kind)], bins: &[(usize,usize)]) -> usize {
    let selected: Vec<_> = items.iter().filter(|row| row.1 == query.kind).map(|row| row.0).collect();
    let matching_bins: Vec<_> = bins.iter().filter(|row| row.1 == query.zone).map(|row| row.0).collect();
    selected.iter().flat_map(|left| matching_bins.iter().map(move |right| left == right))
        .filter(|equal| *equal).count()
}

fn table(code: usize) -> Vec<(usize,usize)> {
    let row = |v: usize| (v / 2, v % 2);
    match code {
        0 => vec![],
        1..=4 => vec![row(code - 1)],
        _ => vec![row((code - 5) / 4),row((code - 5) % 4)],
    }
}

fn main() {
    let kinds = [Kind::Washer,Kind::Bolt];
    let items = [(0,Kind::Washer);2];
    let bins = [(0,1);2];
    assert_eq!(evaluate(&CountInventory {kind: Kind::Washer,zone: 1},&items,&bins),4);
    assert_eq!(evaluate(&CountInventory {kind: Kind::Washer,zone: 0},&items,&bins),0);
    let (mut count,mut total) = (0,0);
    for i in 0..21 {
        for j in 0..21 {
            let items: Vec<_> = table(i).into_iter().map(|(key,k)| (key,kinds[k])).collect();
            let bins = table(j);
            for kind in kinds {
                for zone in 0..2 {
                    let actual = evaluate(&CountInventory {kind,zone},&items,&bins);
                    let expected: usize = (0..2).map(|key| {
                        items.iter().filter(|row| **row == (key,kind)).count() *
                        bins.iter().filter(|row| **row == (key,zone)).count()
                    }).sum();
                    assert_eq!(actual,expected);
                    total += actual;
                    count += 1;
                }
            }
        }
    }
    println!("duplicate_join=4 empty_selection=0 cases={count} total={total}");
}
