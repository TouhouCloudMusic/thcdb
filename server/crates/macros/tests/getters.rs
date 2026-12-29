use macros::Getters;

#[derive(Getters)]
struct Snapshot {
    #[getter(copy)]
    id: i32,
    #[getter(borrow)]
    aliases: Vec<String>,
    #[getter(deref)]
    title: String,
    #[getter(deref)]
    links: Vec<String>,
}

#[test]
fn getters_preserve_const_access_and_return_deref_targets() {
    static SONG: Snapshot = Snapshot {
        id: 1,
        aliases: Vec::new(),
        title: String::new(),
        links: Vec::new(),
    };
    const ID: i32 = SONG.id();
    const ALIASES: &Vec<String> = SONG.aliases();
    let _: fn(&Snapshot) -> &str = Snapshot::title;
    let _: fn(&Snapshot) -> &[String] = Snapshot::links;

    assert_eq!(ID, 1);
    assert!(ALIASES.is_empty());
}
