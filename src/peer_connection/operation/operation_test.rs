use tokio::sync::Mutex;

use super::*;
use crate::error::Result;

#[tokio::test]
async fn test_operations_enqueue() -> Result<()> {
    let ops = Operations::new();
    for _ in 0..100 {
        let results = Arc::new(Mutex::new(vec![0; 16]));
        for k in 0..16 {
            let r = Arc::clone(&results);
            ops.enqueue(Operation::new(
                move || {
                    let r2 = Arc::clone(&r);
                    Box::pin(async move {
                        let mut r3 = r2.lock().await;
                        r3[k] += k * k;
                        r3[k] == 225
                    })
                },
                "test_operations_enqueue",
            ))
            .await?;
        }

        ops.done().await;
        let expected = vec![
            0, 1, 4, 9, 16, 25, 36, 49, 64, 81, 100, 121, 144, 169, 196, 450,
        ];
        {
            let r = results.lock().await;
            assert_eq!(r.len(), expected.len());
            assert_eq!(&*r, &expected);
        }
    }

    Ok(())
}

#[tokio::test]
async fn test_operations_done() -> Result<()> {
    let ops = Operations::new();
    ops.done().await;

    Ok(())
}

/// Closing ends an operation that is still waiting, and drops what it holds.
#[tokio::test]
async fn test_operations_close_ends_a_running_operation() -> Result<()> {
    let ops = Operations::new();
    let (started_tx, mut started_rx) = mpsc::unbounded_channel();
    let held = Arc::new(());
    let h = Arc::clone(&held);
    ops.enqueue(Operation::new(
        move || {
            let _ = started_tx.send(());
            let h = Arc::clone(&h);
            Box::pin(async move {
                std::future::pending::<()>().await;
                drop(h);
                false
            })
        },
        "test_operations_close_ends_a_running_operation",
    ))
    .await?;
    started_rx.recv().await;

    ops.close().await?;
    let ended = async {
        while Arc::strong_count(&held) > 1 {
            tokio::task::yield_now().await;
        }
    };
    let ended = tokio::time::timeout(std::time::Duration::from_secs(5), ended).await;
    assert!(ended.is_ok(), "the operation is still there");

    Ok(())
}
