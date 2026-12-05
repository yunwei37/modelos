// SPDX-License-Identifier: MIT
//! Current graph declarations over an unchanged archived opaque host fixture.
extern crate std;
use std::{string::String, vec::Vec};
pub fn declare(data: &mut Vec<u8>, parts: &std::path::Path) {
    let output = std::process::Command::new("python3")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .args(["-c", r#"import sys,struct
from tools.arch.flash import directory_footer
from tools.paths import paths,build_locks
from kernels.capture.image.flash_descriptor import ROOT,LOCATOR
from tests.support.flash_image import captured_experts
with build_locks(paths['build']): footer=directory_footer(sys.argv[1])
prefix=struct.unpack_from('<Q',footer)[0]
_,origin,extent,version,reserved=LOCATOR.unpack_from(footer,len(footer)-LOCATOR.size)
at=8+origin-prefix;directory=bytearray(footer[at:at+extent]);root=list(ROOT.unpack_from(directory))
experts=captured_experts();name=root[21]+len(experts)
directory=directory[:root[21]]+experts+directory[root[7]:];root[7]=name
ROOT.pack_into(directory,0,*root)
total=(origin+len(directory)+LOCATOR.size+511)&~511
for field in (13,14): struct.pack_into('<Q',directory,root[field],total)
sys.stdout.buffer.write(footer[:at]+directory+bytes(total-origin-len(directory)-LOCATOR.size)
                        +LOCATOR.pack(b'MOSFLEND',origin,len(directory),version,reserved))"#])
        .arg(parts)
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let prefix = u64::from_le_bytes(output.stdout[..8].try_into().unwrap()) as usize;
    data.truncate(prefix);
    data.extend_from_slice(&output.stdout[8..]);
}
