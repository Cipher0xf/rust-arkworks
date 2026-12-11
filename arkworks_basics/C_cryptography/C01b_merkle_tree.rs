// 第 C01b 课　默克尔树哈希与包含证明
// 在仓库根目录运行 cargo run --example C01b_merkle_tree
// 前置知识是第 C01a 课的 SHA-256 摘要和分段输入。
// 学习目标是按 RFC 9162 构造树根和包含证明，再用可信的树根和树大小独立验证。
// 参考 RFC 9162 §2.1。https://www.rfc-editor.org/rfc/rfc9162.html#section-2.1
//
// 预期输出（不含 Cargo 提示）
// 四叶树根 = 5c8dc617d287a4297eb2bcb81b37644b5138e57ad461c657db152109e3fc9fca
// 叶子 C 的证明包含 2 个兄弟摘要，验证通过
// 篡改叶子、索引或证明，验证均失败
// 三叶树根 = 961d2e2be20f538ffdf56962a86d1bd165498f222684ee4c5e02c1e9f852adc5
// 三叶树中叶子 C 的证明包含 1 个兄弟摘要，验证通过

use sha2::{Digest, Sha256};

type Hash = [u8; 32];

fn main() {
    // 1. 四个叶子的树分成 (A, B) 和 (C, D)。
    // 证明 C 在索引 2 处时，只需携带 D 的叶子摘要和 (A, B) 的子树根。
    let leaves: [&[u8]; 4] = [b"A", b"B", b"C", b"D"];
    let root = merkle_root(&leaves);
    let root_hex = to_hex(&root);
    assert_eq!(
        root_hex,
        "5c8dc617d287a4297eb2bcb81b37644b5138e57ad461c657db152109e3fc9fca"
    );
    // 库对照。把固定四叶树展开为两层单次摘要调用，核对递归与分段输入得到的根。
    let [a, b, c, d] = (*b"ABCD").map(|byte| Sha256::digest([0x00, byte]));
    let prefix = &[0x01_u8][..];
    let left = Sha256::digest([prefix, a.as_slice(), b.as_slice()].concat());
    let right = Sha256::digest([prefix, c.as_slice(), d.as_slice()].concat());
    let reference_root: Hash =
        Sha256::digest([prefix, left.as_slice(), right.as_slice()].concat()).into();
    assert_eq!(root, reference_root);
    println!("四叶树根 = {root_hex}");

    let tree_size = leaves.len();
    let leaf_index = 2;
    let leaf = leaves[leaf_index];
    let proof = inclusion_proof(&leaves, leaf_index).expect("索引在树的范围内");
    assert_eq!(proof, [hash_leaf(b"D"), merkle_root(&leaves[..2])]);

    // 验证者从同一可信树头取得树根与树大小，再用叶子、索引和证明检查指定位置。
    assert!(verify_inclusion(leaf, leaf_index, tree_size, &proof, &root));
    println!("叶子 C 的证明包含 {} 个兄弟摘要，验证通过", proof.len());

    // 2. 保持原来的可信树根，分别改动叶子内容、叶子位置和兄弟摘要。
    assert!(!verify_inclusion(
        b"X", leaf_index, tree_size, &proof, &root
    ));
    assert!(!verify_inclusion(leaf, 3, tree_size, &proof, &root));
    assert!(!verify_inclusion(leaf, tree_size, tree_size, &proof, &root));
    let mut altered = proof.clone();
    altered[0][0] ^= 1;
    assert!(!verify_inclusion(
        leaf, leaf_index, tree_size, &altered, &root
    ));
    assert!(!verify_inclusion(
        leaf,
        leaf_index,
        tree_size,
        &proof[..1],
        &root
    ));
    let mut extended = proof;
    extended.push(hash_leaf(b"E"));
    assert!(!verify_inclusion(
        leaf, leaf_index, tree_size, &extended, &root
    ));
    println!("篡改叶子、索引或证明，验证均失败");

    // 3. 三个叶子按 2 + 1 分组。C 自成右子树，证明只携带 (A, B) 的子树根。
    let three_leaves = &leaves[..3];
    let three_root = merkle_root(three_leaves);
    let three_root_hex = to_hex(&three_root);
    assert_eq!(
        three_root_hex,
        "961d2e2be20f538ffdf56962a86d1bd165498f222684ee4c5e02c1e9f852adc5"
    );
    println!("三叶树根 = {three_root_hex}");
    let proof = inclusion_proof(three_leaves, leaf_index).expect("索引在树的范围内");
    assert_eq!(proof, [merkle_root(&leaves[..2])]);
    assert!(verify_inclusion(
        leaf,
        leaf_index,
        three_leaves.len(),
        &proof,
        &three_root
    ));
    println!(
        "三叶树中叶子 C 的证明包含 {} 个兄弟摘要，验证通过",
        proof.len()
    );

    // 4. 一叶树的根就是叶子摘要，证明为空。空树没有可供验证的叶子。
    let single = [leaf];
    let single_root = merkle_root(&single);
    assert_eq!(single_root, hash_leaf(leaf));
    assert_eq!(inclusion_proof(&single, 0), Some(Vec::new()));
    assert!(verify_inclusion(leaf, 0, 1, &[], &single_root));
    let empty_root = merkle_root(&[]);
    assert_eq!(
        to_hex(&empty_root),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert!(inclusion_proof(&[], 0).is_none());
    assert!(!verify_inclusion(leaf, 0, 0, &[], &empty_root));

    // 单片空叶仍要哈希叶子前缀 0x00。它有索引 0 和一份空证明。
    let empty_leaf_root = merkle_root(&[b""]);
    assert_ne!(empty_leaf_root, empty_root);
    assert!(verify_inclusion(b"", 0, 1, &[], &empty_leaf_root));
}

fn hash_leaf(leaf: &[u8]) -> Hash {
    // 叶子使用前缀 0x00。分段输入与先拼接再哈希等价。
    let mut hasher = Sha256::new();
    hasher.update([0x00]);
    hasher.update(leaf);
    hasher.finalize().into()
}

fn hash_node(left: &Hash, right: &Hash) -> Hash {
    // 内部节点使用前缀 0x01，将叶子与节点的哈希输入分开。左右子树的顺序参与计算。
    let mut hasher = Sha256::new();
    hasher.update([0x01]);
    hasher.update(left);
    hasher.update(right);
    hasher.finalize().into()
}

fn split_point(tree_size: usize) -> usize {
    // tree_size 大于 1。找严格小于 tree_size 的最大 2 的整数次幂。
    1 << (tree_size - 1).ilog2()
}

fn merkle_root(leaves: &[&[u8]]) -> Hash {
    match leaves {
        [] => Sha256::digest([]).into(),
        [leaf] => hash_leaf(leaf),
        _ => {
            let (left, right) = leaves.split_at(split_point(leaves.len()));
            hash_node(&merkle_root(left), &merkle_root(right))
        }
    }
}

fn inclusion_proof(leaves: &[&[u8]], leaf_index: usize) -> Option<Vec<Hash>> {
    if leaf_index >= leaves.len() {
        return None;
    }
    if leaves.len() == 1 {
        return Some(Vec::new());
    }

    let (left, right) = leaves.split_at(split_point(leaves.len()));
    let (subtree, index, sibling) = if leaf_index < left.len() {
        (left, leaf_index, right)
    } else {
        (right, leaf_index - left.len(), left)
    };
    // 递归跟踪目标叶子，返回时依次附上另一侧的根。证明的顺序是由叶到根。
    let mut proof = inclusion_proof(subtree, index)?;
    proof.push(merkle_root(sibling));
    Some(proof)
}

fn verify_inclusion(
    leaf: &[u8],
    leaf_index: usize,
    tree_size: usize,
    proof: &[Hash],
    root: &Hash,
) -> bool {
    if leaf_index >= tree_size {
        return false;
    }
    root_from_proof(hash_leaf(leaf), leaf_index, tree_size, proof).as_ref() == Some(root)
}

fn root_from_proof(
    leaf_hash: Hash,
    leaf_index: usize,
    tree_size: usize,
    proof: &[Hash],
) -> Option<Hash> {
    if tree_size == 1 {
        // 到达叶子时应当正好用完证明。剩余的兄弟摘要表示证明过长。
        return proof.is_empty().then_some(leaf_hash);
    }

    // 从根按树大小和索引找子树方向。证明的最后一项就是紧邻本层的兄弟摘要。
    // 缺项会返回 None。递归返回时再按左右顺序组合，直至重算出整棵树的根。
    let (sibling, rest) = proof.split_last()?;
    let split = split_point(tree_size);
    if leaf_index < split {
        let left = root_from_proof(leaf_hash, leaf_index, split, rest)?;
        Some(hash_node(&left, sibling))
    } else {
        let right = root_from_proof(leaf_hash, leaf_index - split, tree_size - split, rest)?;
        Some(hash_node(sibling, &right))
    }
}

fn to_hex(hash: &Hash) -> String {
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

// 练习（先画树，再运行核对）
// 1. 为三叶树的 B 生成证明，标出每个兄弟摘要位于左边还是右边，预测证明长度。
// 2. 调换四叶树中 A 与 B 的位置，检查根与 C 的证明怎样变化。
//
// 接口练习
// 用 Sha256::digest 对 [0x00, b'C'] 一次性求摘要，与 hash_leaf(b"C") 比较，
// 再对 [b'C'] 求摘要，观察省略叶子前缀后的结果。
// 将两个叶子摘要按 0x01、左、右的顺序拼接成 65 字节，用同一接口核对 hash_node。
