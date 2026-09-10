pub fn Test_Checks_scenario() -> i64 {
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(10));
        eprintln!("Console test timed out after 10 seconds");
        std::process::exit(124);
    });
    std::env::args().nth(1).map(|arg| arg.parse().expect("integer scenario")).unwrap_or(0)
}

pub fn Test_Checks_replay(factory: purust_core::Func1<(), UnknownType>) -> UnknownType {
    Value::Func1(purust_core::Func1::Shared(std::rc::Rc::new(move |_| {
        let action = factory(());
        // This marker must precede all output from the constructed effect.
        println!("constructed");
        for _ in 0..2 {
            assert!(matches!(action.unwrap_func1()(Value::Unit), Value::Unit));
        }
        Value::Unit
    })))
}

pub fn Test_Checks_sleep(milliseconds: i64) -> UnknownType {
    Value::Func1(purust_core::Func1::Shared(std::rc::Rc::new(move |_| {
        std::thread::sleep(std::time::Duration::from_millis(milliseconds as u64));
        Value::Unit
    })))
}
