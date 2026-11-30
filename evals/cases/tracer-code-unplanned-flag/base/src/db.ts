export interface Order {
  id: number;
  customer: string;
  total: number;
}

export interface Db {
  orders(): Promise<Order[]>;
  deleteOrders(ids: number[]): Promise<void>;
}
