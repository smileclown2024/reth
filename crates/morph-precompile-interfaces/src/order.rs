use alloy_sol_types::sol;

sol! {
    /// Order precompile interface
    ///
    /// # Function Selectors and Signatures
    ///
    /// The `sol!` macro generates function selectors (4-byte signature hashes) that can be
    /// accessed via the generated call structs:
    ///
    /// ```rust
    /// use morph_precompile_interfaces::order::IOrderPrecompile;
    /// use alloy_sol_types::SolCall;
    ///
    /// // Access function selectors (4-byte hashes)
    /// let place_order_selector = IOrderPrecompile::placeOrderCall::SELECTOR;    // 0x...
    ///
    /// // Get function signature strings
    /// let signature = IOrderPrecompile::placeOrderCall::SIGNATURE;  // "placeOrder(bytes)"
    /// ```
    interface IOrderPrecompile {
        /// Place an order
        function placeOrder(bytes calldata data) external;

        /// Cancel an order
        function cancelOrder(bytes calldata data) external;
    }
}
