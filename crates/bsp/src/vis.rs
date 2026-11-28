pub struct Visibility {
    pub num_clusters: usize,
    pvs: Vec<Vec<u8>>,
    pas: Vec<Vec<u8>>,
}

fn decompress_row(data: &[u8], start: usize, bytes: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes);
    let mut i = start;
    while out.len() < bytes && i < data.len() {
        if data[i] != 0 {
            out.push(data[i]);
            i += 1;
        } else {
            let run = *data.get(i + 1).unwrap_or(&0) as usize;
            let n = run.min(bytes - out.len());
            out.extend(std::iter::repeat_n(0u8, n));
            i += 2;
            if run == 0 {
                break;
            }
        }
    }
    out.resize(bytes, 0);
    out
}

impl Visibility {
    pub fn parse(data: &[u8]) -> Option<Self> {
        if data.len() < 4 {
            return None;
        }
        let n = i32::from_le_bytes(data[0..4].try_into().unwrap());
        if n <= 0 || data.len() < 4 + n as usize * 8 {
            return None;
        }
        let n = n as usize;
        let row = n.div_ceil(8);
        let mut pvs = Vec::with_capacity(n);
        let mut pas = Vec::with_capacity(n);
        for c in 0..n {
            let o = 4 + c * 8;
            let pvs_ofs = i32::from_le_bytes(data[o..o + 4].try_into().unwrap()) as usize;
            let pas_ofs = i32::from_le_bytes(data[o + 4..o + 8].try_into().unwrap()) as usize;
            pvs.push(decompress_row(data, pvs_ofs, row));
            pas.push(decompress_row(data, pas_ofs, row));
        }
        Some(Self { num_clusters: n, pvs, pas })
    }

    pub fn pvs_row(&self, cluster: usize) -> Option<&[u8]> {
        self.pvs.get(cluster).map(|v| v.as_slice())
    }

    pub fn pas_row(&self, cluster: usize) -> Option<&[u8]> {
        self.pas.get(cluster).map(|v| v.as_slice())
    }

    pub fn can_see(&self, from: usize, to: usize) -> bool {
        match self.pvs.get(from) {
            Some(row) => row.get(to / 8).is_some_and(|b| b & (1 << (to % 8)) != 0),
            None => true,
        }
    }
}
