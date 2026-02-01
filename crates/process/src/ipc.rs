//! 进程间通信 (IPC)
//!
//! 实现消息传递机制，用于进程间通信

use core::sync::atomic::{AtomicU64, Ordering};
use core::ptr;

use harmonic_aarch64::println;

/// 消息类型
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageType {
    /// 数据消息
    Data = 0,
    /// 同步请求
    Request = 1,
    /// 同步响应
    Reply = 2,
    /// 通知
    Notification = 3,
}

impl From<usize> for MessageType {
    fn from(val: usize) -> Self {
        match val {
            0 => MessageType::Data,
            1 => MessageType::Request,
            2 => MessageType::Reply,
            3 => MessageType::Notification,
            _ => MessageType::Data,
        }
    }
}

/// IPC 消息头
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MessageHeader {
    /// 消息类型
    pub msg_type: MessageType,
    /// 发送者进程 ID
    pub sender: usize,
    /// 接收者进程 ID
    pub receiver: usize,
    /// 消息长度
    pub length: usize,
    /// 消息 ID
    pub msg_id: u64,
}

/// IPC 消息
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Message {
    /// 消息头
    pub header: MessageHeader,
    /// 消息数据（最多 8 个 usize）
    pub data: [usize; 8],
}

impl Message {
    /// 创建新消息
    pub const fn new(msg_type: MessageType, sender: usize, receiver: usize) -> Self {
        Self {
            header: MessageHeader {
                msg_type,
                sender,
                receiver,
                length: 0,
                msg_id: 0,
            },
            data: [0; 8],
        }
    }

    /// 设置消息数据
    pub fn set_data(&mut self, data: &[usize]) {
        let len = core::cmp::min(data.len(), 8);
        self.data[0..len].copy_from_slice(&data[0..len]);
        self.header.length = len;
    }

    /// 获取消息数据
    pub fn get_data(&self) -> &[usize] {
        &self.data[0..self.header.length]
    }
}

/// 消息队列状态
#[derive(Debug, Clone, Copy, PartialEq)]
enum QueueState {
    Empty,
    Ready,
    Full,
}

/// 消息队列
#[repr(C)]
pub struct MessageQueue {
    /// 缓冲区
    buffer: [Message; 16],
    /// 头索引（读位置）
    head: usize,
    /// 尾索引（写位置）
    tail: usize,
    /// 队列状态
    state: QueueState,
    /// 消息计数器
    count: usize,
    /// 最大容量
    capacity: usize,
}

impl MessageQueue {
    /// 创建新的消息队列
    pub const fn new() -> Self {
        Self {
            buffer: [Message::new(MessageType::Data, 0, 0); 16],
            head: 0,
            tail: 0,
            state: QueueState::Empty,
            count: 0,
            capacity: 16,
        }
    }

    /// 入队
    ///
    /// 返回 true 如果成功，false 如果队列已满
    pub fn enqueue(&mut self, msg: Message) -> bool {
        if self.count >= self.capacity {
            self.state = QueueState::Full;
            return false;
        }

        self.buffer[self.tail] = msg;
        self.tail = (self.tail + 1) % self.capacity;
        self.count += 1;

        if self.count > 0 {
            self.state = QueueState::Ready;
        }

        true
    }

    /// 出队
    ///
    /// 返回 Some(消息) 如果成功，None 如果队列为空
    pub fn dequeue(&mut self) -> Option<Message> {
        if self.count == 0 {
            self.state = QueueState::Empty;
            return None;
        }

        let msg = self.buffer[self.head];
        self.head = (self.head + 1) % self.capacity;
        self.count -= 1;

        if self.count == 0 {
            self.state = QueueState::Empty;
        } else if self.count < self.capacity {
            self.state = QueueState::Ready;
        }

        Some(msg)
    }

    /// 检查队列是否为空
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// 检查队列是否已满
    pub fn is_full(&self) -> bool {
        self.count >= self.capacity
    }

    /// 获取消息数量
    pub fn len(&self) -> usize {
        self.count
    }
}

/// 全局消息 ID 计数器
static mut NEXT_MSG_ID: u64 = 0;

/// 生成下一个消息 ID
fn next_message_id() -> u64 {
    unsafe {
        let id_ptr = core::ptr::addr_of_mut!(NEXT_MSG_ID);
        *id_ptr = (*id_ptr).wrapping_add(1);
        *id_ptr
    }
}

/// 端点（Endpoint）- 进程通信端点
#[repr(C)]
pub struct Endpoint {
    /// 端点 ID
    pub id: usize,
    /// 拥有者进程 ID
    pub owner: usize,
    /// 接收队列
    recv_queue: MessageQueue,
    /// 是否已连接
    connected: bool,
    /// 对端端点 ID
    peer: usize,
    /// 是否有效
    valid: bool,
}

impl Endpoint {
    /// 创建新端点
    pub const fn new(id: usize, owner: usize) -> Self {
        Self {
            id,
            owner,
            recv_queue: MessageQueue::new(),
            connected: false,
            peer: 0,
            valid: true,
        }
    }

    /// 创建无效端点
    pub const fn invalid() -> Self {
        Self {
            id: 0,
            owner: 0,
            recv_queue: MessageQueue {
                buffer: [Message {
                    header: MessageHeader {
                        msg_type: MessageType::Data,
                        sender: 0,
                        receiver: 0,
                        length: 0,
                        msg_id: 0,
                    },
                    data: [0; 8],
                }; 16],
                head: 0,
                tail: 0,
                state: QueueState::Empty,
                count: 0,
                capacity: 16,
            },
            connected: false,
            peer: 0,
            valid: false,
        }
    }

    /// 发送消息到对端
    ///
    /// # Safety
    /// - 必须确保 peer_endpoint 有效
    pub unsafe fn send(&mut self, msg: Message, peer_endpoint: *mut Endpoint) -> bool {
        if !self.connected {
            println("[IPC] Endpoint not connected");
            return false;
        }

        (*peer_endpoint).recv_queue.enqueue(msg)
    }

    /// 接收消息
    pub fn receive(&mut self) -> Option<Message> {
        self.recv_queue.dequeue()
    }

    /// 连接到对端端点
    pub fn connect(&mut self, peer_id: usize) {
        self.connected = true;
        self.peer = peer_id;
    }

    /// 断开连接
    pub fn disconnect(&mut self) {
        self.connected = false;
        self.peer = 0;
    }

    /// 检查是否有待接收消息
    pub fn has_messages(&self) -> bool {
        !self.recv_queue.is_empty()
    }

    /// 获取待接收消息数量
    pub fn message_count(&self) -> usize {
        self.recv_queue.len()
    }
}

/// 端点管理器
pub struct EndpointManager {
    /// 端点数组
    endpoints: [Endpoint; 256],
    /// 下一个可用端点 ID
    next_id: usize,
}

impl EndpointManager {
    /// 创建新的端点管理器
    pub const fn new() -> Self {
        // 使用 unsafe 来绕过 Copy 限制
        // 这是一个简化的实现，实际使用时会通过 init() 函数正确初始化
        Self {
            endpoints: unsafe { core::mem::zeroed() },
            next_id: 0,
        }
    }

    /// 运行时初始化
    pub fn init(&mut self) {
        for i in 0..256 {
            self.endpoints[i] = Endpoint::invalid();
        }
    }

    /// 创建新端点
    ///
    /// 返回端点 ID，或 None 如果失败
    pub fn create_endpoint(&mut self, owner: usize) -> Option<usize> {
        // 查找空闲槽
        for i in 0..256 {
            if !self.endpoints[i].valid {
                let id = self.next_id;
                self.next_id = self.next_id.wrapping_add(1);

                self.endpoints[i] = Endpoint::new(id, owner);
                println("[IPC] Created endpoint");
                return Some(id);
            }
        }

        None
    }

    /// 获取端点
    ///
    /// # Safety
    /// - `id` 必须是有效的端点 ID
    pub unsafe fn get_endpoint(&mut self, id: usize) -> Option<*mut Endpoint> {
        for i in 0..256 {
            if self.endpoints[i].valid && self.endpoints[i].id == id {
                return Some(&mut self.endpoints[i]);
            }
        }
        None
    }

    /// 销毁端点
    pub fn destroy_endpoint(&mut self, id: usize) -> bool {
        for i in 0..256 {
            if self.endpoints[i].valid && self.endpoints[i].id == id {
                self.endpoints[i] = Endpoint::invalid();
                println("[IPC] Destroyed endpoint");
                return true;
            }
        }
        false
    }

    /// 连接两个端点
    pub fn connect_endpoints(&mut self, id1: usize, id2: usize) -> bool {
        unsafe {
            if let Some(ep1) = self.get_endpoint(id1) {
                if let Some(ep2) = self.get_endpoint(id2) {
                    (*ep1).connect(id2);
                    (*ep2).connect(id1);
                    println("[IPC] Connected endpoints");
                    return true;
                }
            }
        }
        false
    }

    /// 发送消息
    ///
    /// # Safety
    /// - `from_id` 和 `to_id` 必须是有效的端点 ID
    pub unsafe fn send_message(&mut self, from_id: usize, to_id: usize, msg: Message) -> bool {
        if let Some(from_ep) = self.get_endpoint(from_id) {
            if let Some(to_ep) = self.get_endpoint(to_id) {
                (*from_ep).send(msg, to_ep)
            } else {
                false
            }
        } else {
            false
        }
    }

    /// 接收消息
    ///
    /// # Safety
    /// - `id` 必须是有效的端点 ID
    pub unsafe fn receive_message(&mut self, id: usize) -> Option<Message> {
        if let Some(ep) = self.get_endpoint(id) {
            (*ep).receive()
        } else {
            None
        }
    }
}

/// 全局端点管理器
static mut ENDPOINT_MANAGER: EndpointManager = EndpointManager::new();

/// 初始化 IPC 子系统
pub fn ipc_init() {
    unsafe {
        let mgr_ptr = core::ptr::addr_of_mut!(ENDPOINT_MANAGER);
        (*mgr_ptr).init();
    }
    // TODO: println!("[IPC] IPC subsystem initialized");
}

/// 创建端点
pub fn create_endpoint(owner: usize) -> Option<usize> {
    unsafe {
        let mgr_ptr = core::ptr::addr_of_mut!(ENDPOINT_MANAGER);
        (*mgr_ptr).create_endpoint(owner)
    }
}

/// 销毁端点
pub fn destroy_endpoint(id: usize) -> bool {
    unsafe {
        let mgr_ptr = core::ptr::addr_of_mut!(ENDPOINT_MANAGER);
        (*mgr_ptr).destroy_endpoint(id)
    }
}

/// 连接两个端点
pub fn connect_endpoints(id1: usize, id2: usize) -> bool {
    unsafe {
        let mgr_ptr = core::ptr::addr_of_mut!(ENDPOINT_MANAGER);
        (*mgr_ptr).connect_endpoints(id1, id2)
    }
}

/// 发送消息
///
/// # 参数
/// - `from_id`: 发送端点 ID
/// - `to_id`: 接收端点 ID
/// - `msg_type`: 消息类型
/// - `data`: 消息数据
pub fn send_message(from_id: usize, to_id: usize, msg_type: MessageType, data: &[usize]) -> bool {
    unsafe {
        let mut msg = Message::new(msg_type, from_id, to_id);
        msg.set_data(data);
        msg.header.msg_id = next_message_id();

        let mgr_ptr = core::ptr::addr_of_mut!(ENDPOINT_MANAGER);
        (*mgr_ptr).send_message(from_id, to_id, msg)
    }
}

/// 接收消息
///
/// # 参数
/// - `id`: 端点 ID
///
/// 返回接收到的消息，如果没有消息则返回 None
pub fn receive_message(id: usize) -> Option<Message> {
    unsafe {
        let mgr_ptr = core::ptr::addr_of_mut!(ENDPOINT_MANAGER);
        (*mgr_ptr).receive_message(id)
    }
}

/// 同步发送-接收（阻塞式 RPC）
///
/// # 参数
/// - `from_id`: 发送端点 ID
/// - `to_id`: 接收端点 ID
/// - `request`: 请求数据
///
/// 返回响应消息
pub fn send_receive_sync(from_id: usize, to_id: usize, request: &[usize]) -> Option<Message> {
    // 发送请求
    if !send_message(from_id, to_id, MessageType::Request, request) {
        println("[IPC] Failed to send request");
        return None;
    }

    // 等待响应（简单轮询，实际应该使用阻塞机制）
    for _ in 0..1000 {
        if let Some(msg) = receive_message(from_id) {
            if msg.header.msg_type == MessageType::Reply {
                return Some(msg);
            }
        }
    }

    println("[IPC] Timeout waiting for response");
    None
}

/// 回复消息
///
/// # 参数
/// - `original_msg`: 原始消息
/// - `reply_data`: 回复数据
pub fn reply_message(original_msg: &Message, reply_data: &[usize]) -> bool {
    unsafe {
        let mgr_ptr = core::ptr::addr_of_mut!(ENDPOINT_MANAGER);

        // 发送回复到原始发送者
        let mut msg = Message::new(MessageType::Reply, original_msg.header.receiver, original_msg.header.sender);
        msg.set_data(reply_data);
        msg.header.msg_id = next_message_id();

        (*mgr_ptr).send_message(
            original_msg.header.receiver,
            original_msg.header.sender,
            msg,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_size() {
        assert_eq!(core::mem::size_of::<Message>(), 80);
    }

    #[test]
    fn test_queue_operations() {
        let mut queue = MessageQueue::new();

        let msg = Message::new(MessageType::Data, 1, 2);

        assert!(queue.is_empty());
        assert!(queue.enqueue(msg));
        assert!(!queue.is_empty());
        assert_eq!(queue.len(), 1);

        let received = queue.dequeue();
        assert!(received.is_some());
        assert!(queue.is_empty());
    }

    #[test]
    fn test_endpoint_create() {
        let mut mgr = EndpointManager::new();
        let id = mgr.create_endpoint(1);
        assert!(id.is_some());
    }
}
