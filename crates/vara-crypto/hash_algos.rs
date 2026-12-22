// my genuine reaction
const SHA256_K: &[u32] = &[
    0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,
    0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
    0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,
    0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
    0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,
    0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
    0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,
    0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
    0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,
    0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
    0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,
    0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
    0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,
    0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
    0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,
    0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2,
];

fn big_sig_0(x: u32) -> u32 {
    x.rotate_right(2) ^ x.rotate_right(13) ^ x.rotate_right(22)
}


fn big_sig_1(x: u32) -> u32 {
    x.rotate_right(6) ^ x.rotate_right(11) ^ x.rotate_right(25)
}

fn choose(x: u32,y: u32,z: u32) -> u32 {
    (x & y) ^ (!x & z)
}

fn majority(x: u32,y: u32,z: u32) -> u32 {
    (x & y) ^ (x & z) ^ (y & z)
}

// decided to handroll these because they're like 100 lines long
// tests will be done in tests/crypto.spec.luau
pub fn sha256(data: Vec<u8>) -> Vec<u8> {
    let length = data.len();
    let zero_pad = (56usize.wrapping_sub((length + 1) % 64)) % 64;

    let mut processed = Vec::from(data);
    processed.push(0x80);
    processed.resize(length + zero_pad + 1,0);

    let bit_length = length as u64 * 8;

    processed.extend_from_slice(&bit_length.to_be_bytes());

    // each inital hash value is the first 32bit of the fractional part of the square roots of the first 8 prime numbers.
    let mut hash_values: [u32;8] = [
        0x6a09e667,
        0xbb67ae85,
        0x3c6ef372,
        0xa54ff53a,
        0x510e527f,
        0x9b05688c,
        0x1f83d9ab,
        0x5be0cd19,
    ];

    for chunk in processed.chunks_exact(64) {
        let mut words = [0u32;64];

        for i in 0..16 {
            let offset = i * 4;
            words[i] = u32::from_be_bytes([
                chunk[offset],
                chunk[offset+1],
                chunk[offset+2],
                chunk[offset+3],
            ])
        }

        // derive the other words from the first 16 words.
        for i in 16..64 {
            let w_2 = words[i - 2];
            let w_7 = words[i - 7];
            let w_15 = words[i - 15];
            let w_16 = words[i - 16];

            let sig_0 = w_15.rotate_right(7) ^ w_15.rotate_right(18) ^ (w_15 >> 3);
            let sig_1 = w_2.rotate_right(17) ^ w_2.rotate_right(19) ^ (w_2 >> 10);
            
            words[i] = sig_1.wrapping_add(w_7).wrapping_add(sig_0).wrapping_add(w_16);
        }

        let mut a = hash_values[0];
        let mut b = hash_values[1];
        let mut c = hash_values[2];
        let mut d = hash_values[3];
        let mut e = hash_values[4];
        let mut f = hash_values[5];
        let mut g = hash_values[6];
        let mut h = hash_values[7];

        for i in 0..64 {
            let t_1 = h.wrapping_add(big_sig_1(e)).wrapping_add(choose(e,f,g)).wrapping_add(SHA256_K[i]).wrapping_add(words[i]);
            let t_2 = big_sig_0(a).wrapping_add(majority(a,b,c));
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t_1);
            d = c;
            c = b;
            b = a;
            a = t_1.wrapping_add(t_2);
        }

        hash_values[0] = hash_values[0].wrapping_add(a);
        hash_values[1] = hash_values[1].wrapping_add(b);
        hash_values[2] = hash_values[2].wrapping_add(c);
        hash_values[3] = hash_values[3].wrapping_add(d);
        hash_values[4] = hash_values[4].wrapping_add(e);
        hash_values[5] = hash_values[5].wrapping_add(f);
        hash_values[6] = hash_values[6].wrapping_add(g);
        hash_values[7] = hash_values[7].wrapping_add(h);
    }

    let mut result = Vec::with_capacity(32);

    for value in hash_values {
        result.extend_from_slice(&value.to_be_bytes());
    }

    result
}

pub fn sha3(_data: Vec<u8>) -> Vec<u8> {
    unimplemented!()
}


pub fn keccak256(_data: Vec<u8>) -> Vec<u8> {
    unimplemented!()
}