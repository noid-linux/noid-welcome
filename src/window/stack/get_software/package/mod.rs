// SPDX-License-Identifier: GPL-3.0-or-later
/* src/window/stack/get_software/package/mod.rs
 * Copyright (C) 2026 Naz <ndpm13@ch-naseem.com>
 */

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

mod imp;

glib::wrapper! {
    pub struct PackageObject(ObjectSubclass<imp::PackageObject>);
}

impl PackageObject {
    pub fn new(pkgname: &str, version: &str, short_desc: &str) -> Self {
        glib::Object::builder()
            .property(
                "icon",
                "/com/ch-naseem/NoidWelcome/images/package-x-generic.svg",
            )
            .property("pkgname", pkgname)
            .property("version", version)
            .property("short_desc", short_desc)
            .build()
    }
}
