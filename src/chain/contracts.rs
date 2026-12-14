use alloy::sol;

sol! {
    struct QuoteExactInputSingleParams {
        address tokenIn;
        address tokenOut;
        uint256 amountIn;
        uint24 fee;
        uint160 sqrtPriceLimitX96;
    }

    function quoteExactInputSingle(QuoteExactInputSingleParams memory params)
    public
    override
    returns (
            uint256 amountOut,
            uint160 sqrtPriceX96After,
            uint32 initializedTicksCrossed,
            uint256 gasEstimate,
        );
}

sol! {
    #[sol(rpc)]
    contract LiquidityPool {
        function symbol() public view returns (string);
        function getReserves() public view returns (uint112, uint112, uint32);
        function token0() public view returns (address);
        function token1() public view returns (address);
    }
}

sol! {
    #[sol(rpc)]
    contract ERC20 {
        function symbol() public view returns (string);
        function decimals() public view returns (uint8);
    }
}

sol! {
    #[sol(rpc)]
    contract V2Pool {
        function getReserves() public view returns (uint112, uint112, uint32);
    }
}

sol! {
    #[sol(rpc)]
    contract V3Pool {
        function tickSpacing() public view returns (int24);
        function fee() public view returns (uint24);
    }
}
