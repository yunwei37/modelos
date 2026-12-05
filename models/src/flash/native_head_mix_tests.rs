// SPDX-License-Identifier: MIT
extern crate std;

use crate::flash::{self, Model};
use std::vec::Vec;

fn source() -> &'static serde_json::Value {
    static SOURCE: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    SOURCE.get_or_init(|| {
        crate::flash::runtime::tests::original_capture(r#"
c=recipe
out=[]
for rows in (1,2,4,5,6):
 p=next(p for p in a.programs['programs'] if p['name'].startswith(f'window-{rows}-'))
 calls=a.invocations(p['name'],tolerate_missing=True,ordinals=set(range(p['qmds']-24,p['qmds'])))
 v=[v for v in calls if 'gr_up_v4_kernel' in v['name']][-1]
 pub=next(pub for pub in p['publications'] if pub['seq']==v['publication'])
 raw=a.parameter_bytes(pub,v['constant0']+0x380,1376)
 out.append(dict(rows=rows,name=v['name'],parameters=list(raw),grid=v['grid'],block=v['block']))
print(json.dumps(out))
"#)
    })
}

fn source_bytes(rows: u32) -> Vec<u8> {
    source()
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["rows"] == rows)
        .unwrap()["parameters"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_u64().unwrap() as u8)
        .collect()
}

#[test]
fn final_mixer_source_has_global_weights_and_no_injection_or_write() {
    let data = flash::runtime::tests::physical_parts().unwrap();
    let model = Model::parse(&data).unwrap();
    let (_weight_owner, weight_maps) = crate::flash::runtime::tests::mapped_weights(&model);
    let weight_refs: std::vec::Vec<_> = weight_maps.iter().collect();
    unsafe { model.prompt().weights().bind(&weight_refs) };
    let weights = model.prompt().weights();
    let globals = [1, 2, 3].map(|role| weights.global(role).unwrap());
    for rows in [1, 2, 4, 5, 6] {
        let raw = source_bytes(rows);
        for i in 0..rows {
            let r = &raw[i as usize * 168..(i as usize + 1) * 168];
            assert_eq!(r[16], 0);
            assert_eq!(&r[40..64], &globals.map(|w| w.data).into_iter().flat_map(u64::to_le_bytes).collect::<Vec<_>>());
            assert!([24..40, 64..72, 96..104, 112..168].into_iter().all(|range| r[range].iter().all(|b| *b == 0)));
        }
        assert_eq!(u32::from_le_bytes(raw[1352..1356].try_into().unwrap()), rows);
    }
}
