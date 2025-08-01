use serde::{Serialize, Deserialize};
use serde_json;

#[derive(Serialize, Deserialize, Debug)] // 자동 구현
struct Person {
    name: String,
    age: u8,
    email: String,
    is_student: bool,
    scores: Vec<u32>,
}

fn main() {
    let person = Person {
        name: String::from("Alice"),
        age: 30,
        email: String::from("alice@example.com"),
        is_student: false,
        scores: vec![85, 90, 92],
    };

    // JSON 문자열로 예쁘게 직렬화 (pretty-print)
    let json_str = serde_json::to_string_pretty(&person).unwrap();
    println!("직렬화된 JSON:\n{}", json_str);

    // JSON 문자열을 다시 구조체로 역직렬화
    let deserialized_person: Person = serde_json::from_str(&json_str).unwrap();
    println!(
        "역직렬화된 구조체: name = {}, age = {}, email = {}, is_student = {}, scores = {:?}, 전체 구조체: {:?}",
        deserialized_person.name,
        deserialized_person.age,
        deserialized_person.email,
        deserialized_person.is_student,
        deserialized_person.scores,
        deserialized_person
    );
}