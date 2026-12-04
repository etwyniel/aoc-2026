use aoc_framework::*;

pub struct Day04;

impl_day!(Day04::{part1, part2}: 2026[4], r"
rgbrgbrg
?rv
o??v???y
??bg?v??
??b?????
???
",
r"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
");

fn letter_to_mask(b: u8) -> u64 {
    match b {
        b'r' => 1 << 0,
        b'o' => 1 << 1,
        b'y' => 1 << 2,
        b'g' => 1 << 3,
        b'b' => 1 << 4,
        b'v' => 1 << 5,
        _ => 0xff,
    }
}

fn parse(s: &[u8]) -> u64 {
    s.iter()
        .rev()
        .fold(!0, |acc, &b| (acc << 8) | letter_to_mask(b))
}

/// debug util
#[allow(unused)]
fn print_seq(seq: u64) -> String {
    let mut buf = String::with_capacity(8);
    for i in 0..8 {
        let c = match (seq >> (i * 8)) & 0xff {
            0b00000001 => 'r',
            0b00000010 => 'o',
            0b00000100 => 'y',
            0b00001000 => 'g',
            0b00010000 => 'b',
            0b00100000 => 'v',
            0b11111111 => '?',
            0 => '0',
            _ => '#',
        };
        buf.push(c);
    }
    buf
}

fn min_len(seq: u64) -> u64 {
    let mut mask = 0;
    (1..8)
        .find(|&len| {
            mask = (mask << 8) | 0xff;
            let mut subseq = seq & mask;
            (1..8u32.div_ceil(len)).all(|n| {
                subseq &= seq >> (len * n * 8);
                for x in 0..len.min(8 - n * len) {
                    if (subseq >> (x * 8)) & 0xff == 0 {
                        return false;
                    }
                }
                true
            })
        })
        .unwrap_or(8) as u64
}

#[aoc(part = 1, example = 16)]
fn part1(input: &[u8]) -> u64 {
    input
        .trim_ascii()
        .split(|&b| b == b'\n')
        .map(parse)
        .map(min_len)
        .sum()
}

#[aoc(part = 2, example = 16)]
fn part2(input: &[u8]) -> u64 {
    // build whole sequence
    let seq = input
        .iter()
        .flat_map(|&b| (!b.is_ascii_whitespace()).then_some(letter_to_mask(b) as u8))
        .collect_vec();
    // re-usable buffer to store the subsequence being tested
    let mut subseq = Vec::with_capacity(20);
    for len in 1..seq.len() {
        subseq.clear();
        subseq.extend_from_slice(&seq[..len]);
        let fits = seq.chunks(len).skip(1).all(|chunk| {
            // compare subsequence with current chunk
            // use zip to crop subseq to the length of the chunk
            subseq.iter_mut().zip(chunk.iter()).all(|(sub, cmp)| {
                // store comparison result in subsequence element
                // in order to convert '?'s to a specific letter
                // which must match in the rest of the sequence
                *sub &= cmp;
                // if comparison results in 0, the subsequence does not match
                *sub != 0
            })
        });
        if fits {
            return len as u64;
        }
    }
    seq.len() as u64
}
