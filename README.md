# w-rust-practice

러스트 스터디 예제와 연습문제를 한 Cargo workspace에서 관리합니다.

## 구성

- `examples/ch04-ownership-clone`: 기존 `my_project`의 소유권/`Clone` 예제
- `examples/ch06-book-examples`: Rust Book 6장 열거형과 패턴 매칭 예제
- `week10`: 10주차 제네릭, 트레이트, 라이프타임 예제
- `exercises`: 주제별 연습문제

10주차의 실행 순서와 각 예제에 대한 설명은 [`week10/README.md`](week10/README.md)를 참고하세요.

## 전체 확인

```bash
cargo fmt --all --check
cargo check --workspace --all-targets
cargo test -p week10
```

`exercises`의 테스트는 학습자가 구현할 `todo!`를 포함하므로 각 문제를 푼 뒤 패키지별로 실행합니다.
