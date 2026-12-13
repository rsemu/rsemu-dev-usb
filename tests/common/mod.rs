//! Build the catalog of families these integration tests use.

use rsemu_core::machine::Catalog;

pub(crate) fn catalog() -> Catalog {
    let mut c = Catalog::new();
    rsemu_cpu_riscv::register(&mut c).expect("the test families compose");
    rsemu_bus::register(&mut c).expect("the test families compose");
    rsemu_dev_storage::register(&mut c).expect("the test families compose");
    rsemu_dev_platform::register(&mut c).expect("the test families compose");
    rsemu_dev_usb::register(&mut c).expect("the test families compose");
    c
}
