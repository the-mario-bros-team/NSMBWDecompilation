fn main() {
    let sources = [
        "upstream/ogws/nand_fs.c",
        "upstream/ogws/ipc.c",
        "upstream/ogws/dvd.c",
        "upstream/ogws/gx_light.c",
        "upstream/ogws/wpad.c",
        "upstream/ogws/os_mutex.c",
        "upstream/ogws/os_thread.c",
        "upstream/ogws/os_alarm.c",
        "upstream/bte/gki_ppc.c",
        "upstream/bte/gki_buffer.c",
        "upstream/bte/gki_time.c",
        "upstream/bte/hci.c",
        "upstream/bte/hidh_conn.c",
        "upstream/bte/l2cap.c",
        "upstream/bte/btm.c",
        "upstream/bte/btm_dev.c",
        "upstream/bte/bta_hh.c",
    ];
    println!("cargo:rerun-if-changed=upstream/bte/bt_types.h");
    for source in sources {
        println!("cargo:rerun-if-changed={source}");
    }
    cc::Build::new().files(sources).compile("ogws");
}
