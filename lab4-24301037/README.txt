实验4 多道程序与协作式调度
学号 24301037

三个测试应用每次输出一行后主动 yield，默认每个应用输出5行。
构建顺序：cd user && make build；cd ../os && make build；make run。
需要此前实验已可用的 nightly Rust、riscv64gc-unknown-none-elf target、
cargo-binutils、llvm-tools-preview、python3、make、QEMU RISC-V。
内核依赖版本延续实验3：riscv=0.10.1、lazy_static=1.4.0。
bootloader/opensbi.bin 使用老师提供的文件，不能用任意当前固件替代。

工程在独立目录中，未覆盖实验3。没有在本机执行RISC-V编译或QEMU验证。
请按同目录的截图验证指令逐项验证；本文件不是运行通过证明。

与讲义的细小调整：写完应用代码后执行 fence.i；检查应用数和大小；
用 UnsafeCell 保存可变静态栈，避免通过共享只读存储写入上下文；
__switch 当前上下文指针使用可写指针；丢弃RefCell借用后才切换；
应用异常标记 Exited 并切换，防止空分支反复返回故障指令。
TaskContext仍按讲义保存ra和s0-s11，共104字节；不单独增加sp字段。
本内核只有单核协作调度，不支持时间片抢占、地址空间隔离或真正的IO阻塞唤醒。
