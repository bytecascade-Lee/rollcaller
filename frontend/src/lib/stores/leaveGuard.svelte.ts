type Guard = () => Promise<boolean>;

class LeaveGuard {
  #guard = $state<Guard | null>(null);

  /** 登记守卫，返回注销函数 */
  hold(guard: Guard): () => void {
    this.#guard = guard;
    return () => {
      if (this.#guard === guard) {
        this.#guard = null;
      }
    };
  }

  /** 是否放行 */
  async allow(): Promise<boolean> {
    const guard = this.#guard;
    return guard === null ? true : await guard();
  }
}

export const leaveGuard = new LeaveGuard();
