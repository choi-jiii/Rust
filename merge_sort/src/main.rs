
fn merge_sort(arr: Vec<i32>) -> Vec<i32> {
    // 원소가 1개 이하이면 이미 정렬된 상태이므로 그대로 반환 (재귀 종료 조건)
    if arr.len() <= 1 {
        return arr;
    }

    // 배열을 절반으로 나눔
    let mid: usize = arr.len() / 2;
    let left: Vec<i32> = merge_sort(arr[..mid].to_vec());
    let right: Vec<i32> = merge_sort(arr[mid..].to_vec());

    merge(left, right)   // 정렬된 두 절반을 병합
}

// 두 개의 정렬된 벡터를 하나로 병합하는 함수
fn merge(left: Vec<i32>, right: Vec<i32>) -> Vec<i32> {
    let mut result: Vec<i32> = Vec::new(); // 결과를 담을 새 벡터
    let mut i: usize = 0; // left 벡터의 인덱스
    let mut j: usize = 0; // right 벡터의 인덱스

    // 두 벡터가 모두 끝나기 전까지 반복
    while i < left.len() && j < right.len() {
        // 더 작은 값을 result에 추가하고 해당 인덱스를 증가
        if left[i] <= right[j] {
            result.push(left[i]);
            i += 1;
        } else {
            result.push(right[j]);
            j += 1;
        }
    }

    // left 또는 right 중 남아 있는 값들을 result 뒤에 붙이기
    // 슬라이스로 안전하게 처리됨 (빈 경우도 OK)
    result.extend_from_slice(&left[i..]);
    result.extend_from_slice(&right[j..]);

    result // return result; 와 동일. 이 함수의 반환값이 됨
}
fn main() {
    let arr = vec![10, 40, 30, 60, 50, 20, 70]; // 정렬할 벡터
    let sorted = merge_sort(arr); // 병합 정렬 수행
    println!("정렬된 배열: {:?}", sorted); // 결과 출력
}
