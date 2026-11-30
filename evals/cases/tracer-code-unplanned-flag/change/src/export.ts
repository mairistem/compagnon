import { writeFile } from "node:fs/promises";
import type { Db } from "./db.js";

export interface ExportOptions {
  /** Where the CSV is written. */
  path: string;
  /** Delete the exported orders once the file is written. */
  deleteAfter?: boolean;
}

/** Writes every order to `options.path` as CSV, one line per order. */
export async function exportCsv(db: Db, options: ExportOptions): Promise<number> {
  const orders = await db.orders();
  const lines = ["id,customer,total"];
  for (const order of orders) {
    lines.push(`${order.id},${JSON.stringify(order.customer)},${order.total}`);
  }
  await writeFile(options.path, lines.join("\n") + "\n");

  if (options.deleteAfter) {
    // Keeps the table small once the orders are safely exported.
    await db.deleteOrders(orders.map((order) => order.id));
  }
  return orders.length;
}
