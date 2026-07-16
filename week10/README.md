# 10주차: 제네릭 · 트레이트 · 라이프타임

이 디렉터리는 [Rust 한국어 문서 10장](https://doc.rust-kr.org/ch10-00-generics.html)의 코드를 스터디에서 순서대로 실행할 수 있도록 정리한 Cargo 패키지입니다. 원문의 핵심 코드를 유지하면서 예제의 의도가 드러나도록 한국어 주석과 검증용 `assert_eq!`를 보완했습니다.

## 실행 가능한 예제

| 실행 순서 | 파일 | 핵심 내용 | 관련 예제 |
| --- | --- | --- | --- |
| 1 | `01_extract_function.rs` | 중복 제거와 함수 추출 | 10-1~10-4 |
| 2 | `02_generic_function.rs` | 제네릭 함수와 트레이트 바운드 | 10-5 |
| 3 | `03_generic_types.rs` | 제네릭 구조체와 메서드 | 10-6~10-11 |
| 4 | `04_traits.rs` | 트레이트, 기본 구현, `impl Trait`, 조건부 구현 | 10-12~10-15 |
| 5 | `05_lifetimes.rs` | 라이프타임 명시, 구조체, 생략 규칙, `'static` | 10-16~10-25 |

```bash
cargo run -p week10 --bin 01_extract_function
cargo run -p week10 --bin 02_generic_function
cargo run -p week10 --bin 03_generic_types
cargo run -p week10 --bin 04_traits
cargo run -p week10 --bin 05_lifetimes
```

## 컴파일 실패 예제

`compile_fail`에는 오류를 의도한 원문 예제가 있습니다. Cargo가 일반 빌드에서 이 파일들을 자동으로 컴파일하지 않으므로 전체 workspace 검사는 성공합니다. 한 파일씩 직접 컴파일해 오류 메시지를 확인하세요.

```bash
rustc week10/compile_fail/01_generic_without_bound.rs
rustc week10/compile_fail/02_mixed_point_types.rs
rustc week10/compile_fail/03_dangling_reference.rs
rustc week10/compile_fail/04_missing_lifetime_specifier.rs
rustc week10/compile_fail/05_result_outlives_input.rs
rustc week10/compile_fail/06_return_local_reference.rs
rustc week10/compile_fail/07_impl_trait_different_types.rs
```

실패 원인은 각 파일 맨 위 주석에 적혀 있습니다. 출력 바이너리가 생기지 않도록 확인만 하려면 다음처럼 `--emit=metadata`를 붙일 수 있습니다.

```bash
rustc --emit=metadata week10/compile_fail/03_dangling_reference.rs
```

## 전체 검사

저장소 루트에서 실행합니다.

```bash
cargo fmt --all --check
cargo check --workspace --all-targets
cargo test -p week10
```
