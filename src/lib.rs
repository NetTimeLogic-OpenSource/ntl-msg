/*
 * UWM (Universal Web Manager) - Backend
 *
 * Authors:
 *      - Kevin Schaerer <kevin.schaerer@nettimelogic.com>
 *
 * License:
 *      Copyright (c) 2025 NetTimeLogic GmbH, Switzerland
 *
 *      Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
 *      http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
 *      <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
 *      option. This file may not be copied, modified, or distributed
 *      except according to those terms.
 */

pub mod messages {
    #![allow(clippy::all, clippy::pedantic, clippy::nursery)]
    include!(concat!(env!("OUT_DIR"), "/uwm_messages.rs"));
}
