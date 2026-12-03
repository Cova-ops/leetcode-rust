// Definition for a binary tree node.
#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }
}

use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    // [1, None, 2, 3];
    let root = TreeNode {
        val: 1,
        left: None,
        right: Some(Rc::new(RefCell::new(TreeNode {
            val: 2,
            left: Some(Rc::new(RefCell::new(TreeNode {
                val: 3,
                left: None,
                right: None,
            }))),
            right: None,
        }))),
    };
    let root = Some(Rc::new(RefCell::new(root)));

    let answer = Solution::inorder_traversal(root);
    assert_eq!(answer, [1, 3, 2]);

    // [1,2,3,4,5,null,8,null,null,6,7,9]
    let root = TreeNode {
        val: 1,
        left: Some(Rc::new(RefCell::new(TreeNode {
            val: 2,
            left: Some(Rc::new(RefCell::new(TreeNode {
                val: 4,
                left: None,
                right: None,
            }))),
            right: Some(Rc::new(RefCell::new(TreeNode {
                val: 5,
                left: Some(Rc::new(RefCell::new(TreeNode {
                    val: 6,
                    left: None,
                    right: None,
                }))),
                right: Some(Rc::new(RefCell::new(TreeNode {
                    val: 7,
                    left: None,
                    right: None,
                }))),
            }))),
        }))),
        right: Some(Rc::new(RefCell::new(TreeNode {
            val: 3,
            left: None,
            right: Some(Rc::new(RefCell::new(TreeNode {
                val: 8,
                left: Some(Rc::new(RefCell::new(TreeNode {
                    val: 9,
                    left: None,
                    right: None,
                }))),
                right: None,
            }))),
        }))),
    };
    let root = Some(Rc::new(RefCell::new(root)));

    let answer = Solution::inorder_traversal(root);
    assert_eq!(answer, [4, 2, 6, 5, 7, 1, 3, 9, 8]);

    // []
    let root = None;
    let answer = Solution::inorder_traversal(root);
    assert_eq!(answer, []);

    // [1]
    let root = TreeNode {
        val: 1,
        left: None,
        right: None,
    };
    let root = Some(Rc::new(RefCell::new(root)));
    let answer = Solution::inorder_traversal(root);
    assert_eq!(answer, [1]);
}

struct Solution;
impl Solution {
    pub fn inorder_traversal(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        let Some(root) = root else { return vec![] };

        let tree = root.borrow();
        let mut answer = vec![];

        answer.append(&mut Self::inorder_traversal(tree.left.clone()));
        answer.push(tree.val);
        answer.append(&mut Self::inorder_traversal(tree.right.clone()));

        answer
    }
}
