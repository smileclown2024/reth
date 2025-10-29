use alloy_sol_types::sol;

sol! {
    /// Bridge precompile interface
    ///
    /// # Function Selectors and Signatures
    ///
    /// The `sol!` macro generates function selectors (4-byte signature hashes) that can be
    /// accessed via the generated call structs:
    ///
    /// ```rust
    /// use morph_precompile_interfaces::bridge::IBridgePrecompile;
    /// use alloy_sol_types::SolCall;
    ///
    /// // Access function selectors (4-byte hashes)
    /// let deposit_selector = IBridgePrecompile::depositCall::SELECTOR;    // 0x...
    ///
    /// // Get function signature strings
    /// let signature = IBridgePrecompile::depositCall::SIGNATURE;  // "deposit(bytes)"
    /// ```
    interface IBridgePrecompile {
        /// Deposit funds
        function deposit(bytes calldata data) external;

        /// Withdraw funds
        function withdraw(bytes calldata data) external;
    }
}
