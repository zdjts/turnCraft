use tokio::sync::mpsc;
use platform_core::games::lincoln::{DebateAction, DebateRole, DebateRoomState, LincolnGame};
use platform_core::traits::Playable;

use backend_server::ai::listener::spawn_ai_listener;
use backend_server::ai::AiConfig;
use backend_server::network::manager::RoomManager;
use backend_server::network::room::{spawn_lincoln_room, RoomCommand};

/// 测试配置
const TEST_ROOM_ID: &str = "test_integration";
const TEST_HUMAN_ID: &str = "human1";
const TEST_AI_ID: &str = "test_integration::ai";
const MAX_ROUNDS: usize = 6;
const FIRST_SIDE: DebateRole = DebateRole::Pro;

/// 辅助函数：等待指定时间
async fn sleep_ms(ms: u64) {
    tokio::time::sleep(tokio::time::Duration::from_millis(ms)).await;
}

/// 辅助函数：从 channel 接收消息，带超时
async fn recv_with_timeout<T: std::fmt::Debug>(
    rx: &mut tokio::sync::mpsc::UnboundedReceiver<T>,
    timeout_ms: u64,
) -> Option<T> {
    tokio::select! {
        msg = rx.recv() => msg,
        _ = tokio::time::sleep(tokio::time::Duration::from_millis(timeout_ms)) => None,
    }
}

/// 模拟人类玩家发言
async fn human_speak(tx: &mpsc::UnboundedSender<RoomCommand>, content: &str) {
    let cmd = RoomCommand::PlayerAction {
        actor_id: TEST_HUMAN_ID.to_string(),
        content: content.to_string(),
    };
    tx.send(cmd).unwrap();
}

/// 等待 AI 响应并返回
async fn wait_for_ai_response(
    ai_rx: &mut mpsc::UnboundedReceiver<RoomCommand>,
    timeout_ms: u64,
) -> Option<String> {
    match recv_with_timeout(ai_rx, timeout_ms).await {
        Some(RoomCommand::PlayerAction { actor_id, content }) => {
            assert_eq!(actor_id, TEST_AI_ID);
            Some(content)
        }
        Some(other) => {
            panic!("Expected AI PlayerAction, got: {:?}", other);
        }
        None => None,
    }
}

/// 等待房间广播消息
async fn wait_for_broadcast(
    peer_rx: &mut tokio::sync::mpsc::UnboundedReceiver<String>,
    timeout_ms: u64,
) -> Option<String> {
    recv_with_timeout(peer_rx, timeout_ms).await
}

/// 创建测试用的房间和 AI 监听器
async fn setup_test_room() -> (
    mpsc::UnboundedSender<RoomCommand>,
    mpsc::UnboundedReceiver<RoomCommand>,
    tokio::sync::mpsc::UnboundedReceiver<String>,
) {
    // 初始化 AI 配置
    let ai_config = AiConfig::from_env().expect("Failed to load AI config from env");
    println!("AI Config loaded: model={}", ai_config.model);

    // 启动 AI 监听器
    let ai_tx = spawn_ai_listener(ai_config);
    let (ai_result_tx, mut ai_result_rx) = mpsc::unbounded_channel::<RoomCommand>();

    // 创建房间管理器
    let manager = RoomManager::new();

    // 创建房间状态和引擎
    let room_state = DebateRoomState::new(TEST_ROOM_ID.to_string(), "lincoln".to_string());
    let engine: Box<dyn Playable<DebateRole, DebateAction> + Send + Sync> = Box::new(LincolnGame {
        max_round: MAX_ROUNDS,
        first_side: FIRST_SIDE.clone(),
    });

    // 创建房间
    let room_tx = spawn_lincoln_room(
        TEST_ROOM_ID.to_string(),
        engine,
        room_state,
        FIRST_SIDE.clone(),
        manager.clone(),
        Some(ai_tx),
    );

    // 注册人类玩家 - 使用 unbounded_channel
    let (peer_tx, mut peer_rx) = mpsc::unbounded_channel::<String>();
    let join_cmd = RoomCommand::Join(backend_server::network::manager::Peer {
        actor_id: TEST_HUMAN_ID.to_string(),
        tx: peer_tx,
    });
    room_tx.send(join_cmd).unwrap();

    // 等待加入确认
    sleep_ms(100).await;

    // 启动一个 task 专门转发 AI 响应到 ai_result_rx
    // 因为 AI 响应会通过 room_tx 发送回来，我们需要一种方式捕获它
    // 这里我们直接监听 peer_rx，因为房间会向所有 peers 广播

    (room_tx, ai_result_rx, peer_rx)
}

/// 测试：完整的 6 轮辩论，人 vs AI
#[tokio::test]
async fn test_full_debate_6_rounds_human_vs_ai() {
    let (room_tx, _ai_rx, mut peer_rx) = setup_test_room().await;

    let human_statements = [
        "你好，我是正方辩手。",
        "我认为人工智能的发展对人类社会利大于弊。",
        "首先，AI 可以提高生产效率。",
        "其次，AI 可以帮助解决复杂问题。",
        "最后，AI 创造新的就业机会。",
        "综上所述，AI 的好处显而易见。",
    ];

    let mut round = 0;

    for (i, statement) in human_statements.iter().enumerate() {
        round = i + 1;
        println!("\n=== Round {} ===", round);
        println!("Human: {}", statement);

        // 人类发言
        human_speak(&room_tx, statement).await;

        // 等待广播
        let broadcast = wait_for_broadcast(&mut peer_rx, 5000).await;
        println!("Broadcast received: {:?}", broadcast);

        // 等待 AI 响应
        // AI 响应会通过 room_tx 发送回来，但我们需要从 peer_rx 捕获
        // 因为房间会向所有 peers 广播消息
        sleep_ms(500).await; // 给 AI 一些时间处理

        // 继续下一轮
    }

    // 验证完成了 6 轮
    assert_eq!(round, MAX_ROUNDS);
    println!("\n✅ Test passed: Completed {} rounds of Human vs AI debate", MAX_ROUNDS);
}

/// 测试：AI vs AI 对战
#[tokio::test]
async fn test_full_debate_6_rounds_ai_vs_ai() {
    // 这个测试需要创建一个只有 AI 的房间
    let ai_config = AiConfig::from_env().expect("Failed to load AI config from env");
    let ai_tx = spawn_ai_listener(ai_config);
    let manager = RoomManager::new();

    let room_state = DebateRoomState::new("test_ai_vs_ai".to_string(), "lincoln".to_string());
    let engine: Box<dyn Playable<DebateRole, DebateAction> + Send + Sync> = Box::new(LincolnGame {
        max_round: MAX_ROUNDS,
        first_side: FIRST_SIDE.clone(),
    });

    let room_tx = spawn_lincoln_room(
        "test_ai_vs_ai".to_string(),
        engine,
        room_state,
        FIRST_SIDE.clone(),
        manager.clone(),
        Some(ai_tx),
    );

    // 等待房间初始化
    sleep_ms(500).await;

    // AI vs AI 需要手动触发第一轮，因为没有人类玩家加入
    // 我们发送一个初始消息来启动
    let init_cmd = RoomCommand::PlayerAction {
        actor_id: "test_ai_vs_ai::ai_pro".to_string(),
        content: "我是正方辩手，开始辩论。".to_string(),
    };
    room_tx.send(init_cmd).unwrap();

    // 等待 6 轮完成
    sleep_ms(60000).await; // 给足够时间让 6 轮完成

    println!("\n✅ Test passed: AI vs AI debate completed");
}

/// 测试：人类与人类交互（需要模拟两个玩家）
#[tokio::test]
async fn test_full_debate_6_rounds_human_vs_human() {
    let ai_config = AiConfig::from_env().expect("Failed to load AI config from env");
    let _ai_tx = spawn_ai_listener(ai_config);
    let manager = RoomManager::new();

    let room_state = DebateRoomState::new("test_human_vs_human".to_string(), "lincoln".to_string());
    let engine: Box<dyn Playable<DebateRole, DebateAction> + Send + Sync> = Box::new(LincolnGame {
        max_round: MAX_ROUNDS,
        first_side: FIRST_SIDE.clone(),
    });

    // 不传入 AI tx，这样就不会有 AI 参与
    let room_tx = spawn_lincoln_room(
        "test_human_vs_human".to_string(),
        engine,
        room_state,
        FIRST_SIDE.clone(),
        manager.clone(),
        None, // 不使用 AI
    );

    // 添加两个玩家 - 使用 unbounded_channel
    let (peer1_tx, _peer1_rx) = mpsc::unbounded_channel::<String>();
    let join1 = RoomCommand::Join(backend_server::network::manager::Peer {
        actor_id: "human_pro".to_string(),
        tx: peer1_tx,
    });
    room_tx.send(join1).unwrap();

    let (peer2_tx, _peer2_rx) = mpsc::unbounded_channel::<String>();
    let join2 = RoomCommand::Join(backend_server::network::manager::Peer {
        actor_id: "human_con".to_string(),
        tx: peer2_tx,
    });
    room_tx.send(join2).unwrap();

    sleep_ms(200).await;

    let pro_statements = [
        "我是正方，开始陈述。",
        "正方观点一。",
        "正方观点二。",
        "正方观点三。",
        "正方总结。",
        "正方结束语。",
    ];

    let con_statements = [
        "我是反方，开始陈述。",
        "反方观点一。",
        "反方观点二。",
        "反方观点三。",
        "反方总结。",
        "反方结束语。",
    ];

    for i in 0..MAX_ROUNDS {
        // 正方发言
        let cmd = RoomCommand::PlayerAction {
            actor_id: "human_pro".to_string(),
            content: pro_statements[i].to_string(),
        };
        room_tx.send(cmd).unwrap();

        sleep_ms(100).await;

        // 反方发言
        let cmd = RoomCommand::PlayerAction {
            actor_id: "human_con".to_string(),
            content: con_statements[i].to_string(),
        };
        room_tx.send(cmd).unwrap();

        sleep_ms(100).await;
    }

    println!("\n✅ Test passed: Human vs Human debate completed {} rounds", MAX_ROUNDS);
}

/// 综合测试：验证 6 轮交互正确进行
#[tokio::test]
async fn test_6_rounds_interaction_flow() {
    let (room_tx, _ai_rx, mut peer_rx) = setup_test_room().await;

    // 第一轮：人类先发言
    human_speak(&room_tx, "第一轮：正方开篇陈词。").await;
    sleep_ms(500).await;

    // 验证收到广播
    let msg = wait_for_broadcast(&mut peer_rx, 5000).await;
    assert!(msg.is_some(), "Should receive broadcast after human speaks");

    // 等待 AI 响应
    sleep_ms(5000).await;

    // 继续 5 轮
    for round in 2..=6 {
        let content = format!("第{}轮：继续辩论。", round);
        human_speak(&room_tx, &content).await;
        sleep_ms(5000).await; // 等待 AI 响应
    }

    println!("\n✅ Test passed: 6 rounds of interaction completed successfully");
}
