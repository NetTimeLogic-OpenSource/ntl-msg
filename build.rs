/*
 * ntl-msg: A Rust library for handling NetTimeLogic WS messages
 *
 * Authors:
 *      - Kevin Schaerer <kevin.schaerer@nettimelogic.com>
 *
 * License:
 *      Copyright (c) 2025-2026 NetTimeLogic GmbH, Switzerland
 *
 *      Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
 *      http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
 *      <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
 *      option. This file may not be copied, modified, or distributed
 *      except according to those terms.
 */

extern crate prost_build;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=./proto/uwm_messages.proto");

    prost_build::compile_protos(&["uwm_messages.proto"], &["./proto"]).unwrap();
    Ok(())
}
